//! Open windows on COSMIC, through `ext-foreign-toplevel-list` and COSMIC's
//! own toplevel info and management protocols.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

use cosmic_protocols::{
    toplevel_info::v1::client::{
        zcosmic_toplevel_handle_v1::{self as cosmic_handle, ZcosmicToplevelHandleV1},
        zcosmic_toplevel_info_v1::{self as cosmic_info, ZcosmicToplevelInfoV1},
    },
    toplevel_management::v1::client::zcosmic_toplevel_manager_v1::{
        self as cosmic_manager, ZcosmicToplevelManagerV1,
    },
};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, event_created_child,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_registry, wl_seat},
};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self as ext_handle, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self as ext_list, ExtForeignToplevelListV1},
};

use crate::error::{Result, msg};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Toplevel {
    pub id: u32,
    pub app_id: String,
    pub title: String,
    pub activated: bool,
    pub minimized: bool,
    pub fullscreen: bool,
}

pub enum Command {
    Activate(u32),
    Minimize(u32),
}

/// Handle to the background thread that follows the window list.
#[derive(Clone)]
pub struct Windows {
    list: Arc<Mutex<Vec<Toplevel>>>,
    commands: mpsc::Sender<Command>,
}

impl Windows {
    pub fn list(&self) -> Vec<Toplevel> {
        self.list.lock().map(|list| list.clone()).unwrap_or_default()
    }

    pub fn send(&self, command: Command) {
        let _ = self.commands.send(command);
    }
}

struct Entry {
    window: Toplevel,
    handle: ExtForeignToplevelHandleV1,
    cosmic: Option<ZcosmicToplevelHandleV1>,
}

struct State {
    info: ZcosmicToplevelInfoV1,
    windows: BTreeMap<u32, Entry>,
}

pub fn watch() -> Result<Windows> {
    let connection = Connection::connect_to_env().map_err(msg)?;
    let (globals, mut queue) = registry_queue_init::<State>(&connection).map_err(msg)?;
    let handle = queue.handle();
    let info: ZcosmicToplevelInfoV1 = globals.bind(&handle, 2..=3, ()).map_err(msg)?;
    let manager: ZcosmicToplevelManagerV1 = globals.bind(&handle, 1..=4, ()).map_err(msg)?;
    let seat: wl_seat::WlSeat = globals.bind(&handle, 1..=1, ()).map_err(msg)?;
    let _list: ExtForeignToplevelListV1 = globals.bind(&handle, 1..=1, ()).map_err(msg)?;
    let mut state = State { info, windows: BTreeMap::new() };
    // Twice: once for the windows, once for their COSMIC details.
    queue.roundtrip(&mut state).map_err(msg)?;
    queue.roundtrip(&mut state).map_err(msg)?;

    let snapshot = |state: &State| state.windows.values().map(|e| e.window.clone()).collect();
    let list = Arc::new(Mutex::new(snapshot(&state)));
    let (commands, inbox) = mpsc::channel();
    let shared = Arc::clone(&list);
    std::thread::spawn(move || {
        loop {
            match inbox.recv_timeout(Duration::from_millis(250)) {
                Ok(command) => {
                    let (id, activate) = match command {
                        Command::Activate(id) => (id, true),
                        Command::Minimize(id) => (id, false),
                    };
                    if let Some(cosmic) = state.windows.get(&id).and_then(|e| e.cosmic.as_ref()) {
                        if activate {
                            manager.activate(cosmic, &seat);
                        } else {
                            manager.set_minimized(cosmic);
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
            if queue.roundtrip(&mut state).is_err() {
                return;
            }
            if let Ok(mut list) = shared.lock() {
                *list = snapshot(&state);
            }
        }
    });
    Ok(Windows { list, commands })
}

impl Dispatch<ExtForeignToplevelListV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtForeignToplevelListV1,
        event: ext_list::Event,
        _: &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let ext_list::Event::Toplevel { toplevel } = event {
            let id = toplevel.id().protocol_id();
            let cosmic = state.info.get_cosmic_toplevel(&toplevel, queue, id);
            state.windows.insert(
                id,
                Entry {
                    window: Toplevel { id, ..Default::default() },
                    handle: toplevel,
                    cosmic: Some(cosmic),
                },
            );
        }
    }

    event_created_child!(State, ExtForeignToplevelListV1, [
        ext_list::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for State {
    fn event(
        state: &mut Self,
        handle: &ExtForeignToplevelHandleV1,
        event: ext_handle::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let id = handle.id().protocol_id();
        if let ext_handle::Event::Closed = event {
            if let Some(entry) = state.windows.remove(&id) {
                if let Some(cosmic) = entry.cosmic {
                    cosmic.destroy();
                }
                entry.handle.destroy();
            }
        } else if let Some(entry) = state.windows.get_mut(&id) {
            match event {
                ext_handle::Event::Title { title } => entry.window.title = title,
                ext_handle::Event::AppId { app_id } => entry.window.app_id = app_id,
                _ => {}
            }
        }
    }
}

impl Dispatch<ZcosmicToplevelHandleV1, u32> for State {
    fn event(
        state: &mut Self,
        _: &ZcosmicToplevelHandleV1,
        event: cosmic_handle::Event,
        id: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let cosmic_handle::Event::State { state: values } = event
            && let Some(entry) = state.windows.get_mut(id)
        {
            let has = |wanted: cosmic_handle::State| {
                values
                    .chunks_exact(4)
                    .any(|v| u32::from_ne_bytes([v[0], v[1], v[2], v[3]]) == wanted as u32)
            };
            entry.window.minimized = has(cosmic_handle::State::Minimized);
            entry.window.activated = has(cosmic_handle::State::Activated);
            entry.window.fullscreen = has(cosmic_handle::State::Fullscreen);
        }
    }
}

impl Dispatch<ZcosmicToplevelInfoV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZcosmicToplevelInfoV1,
        _: cosmic_info::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }

    // Only sent to version 1 clients, but the child type must be declared.
    event_created_child!(State, ZcosmicToplevelInfoV1, [
        cosmic_info::EVT_TOPLEVEL_OPCODE => (ZcosmicToplevelHandleV1, 0),
    ]);
}

impl Dispatch<ZcosmicToplevelManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZcosmicToplevelManagerV1,
        _: cosmic_manager::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(_: &mut Self, _: &wl_seat::WlSeat, _: wl_seat::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
