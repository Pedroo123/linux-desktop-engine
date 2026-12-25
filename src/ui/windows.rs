//! Open windows, from whichever source the desktop offers.

use gtk4::{gio, glib, prelude::*};

use crate::platform::{Desktop, toplevels};

const BUS_NAME: &str = "org.gnome.Shell";
const PATH: &str = "/io/github/pedroo123/LinuxDesktopEngine/Shell";
const INTERFACE: &str = "io.github.pedroo123.LinuxDesktopEngine.Shell";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub id: u32,
    pub app_id: String,
    pub active: bool,
    pub fullscreen: bool,
}

#[derive(Clone)]
pub enum Source {
    Cosmic(toplevels::Windows),
    Gnome(gio::DBusConnection),
    None,
}

impl Source {
    pub fn connect() -> Self {
        match Desktop::detect() {
            Desktop::Cosmic => match toplevels::watch() {
                Ok(windows) => Self::Cosmic(windows),
                Err(error) => {
                    eprintln!("cannot follow open windows: {error}");
                    Self::None
                }
            },
            Desktop::Gnome => gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)
                .map_or(Self::None, Self::Gnome),
            Desktop::Other => Self::None,
        }
    }

    pub fn list(&self) -> Vec<Window> {
        match self {
            Self::Cosmic(windows) => windows
                .list()
                .into_iter()
                .map(|w| Window {
                    id: w.id,
                    app_id: w.app_id,
                    active: w.activated,
                    fullscreen: w.fullscreen && !w.minimized,
                })
                .collect(),
            Self::Gnome(bus) => call(bus, "List", None)
                .and_then(|reply| reply.child_value(0).get::<Vec<(u32, String, bool, bool)>>())
                .unwrap_or_default()
                .into_iter()
                .map(|(id, app_id, active, fullscreen)| Window { id, app_id, active, fullscreen })
                .collect(),
            Self::None => Vec::new(),
        }
    }

    /// Focuses a window, or minimizes it if it already has focus.
    pub fn toggle(&self, window: &Window) {
        match self {
            Self::Cosmic(windows) => windows.send(if window.active {
                toplevels::Command::Minimize(window.id)
            } else {
                toplevels::Command::Activate(window.id)
            }),
            Self::Gnome(bus) => {
                let method = if window.active { "Minimize" } else { "Activate" };
                call(bus, method, Some(&(window.id,).to_variant()));
            }
            Self::None => {}
        }
    }
}

fn call(bus: &gio::DBusConnection, method: &str, arguments: Option<&glib::Variant>) -> Option<glib::Variant> {
    bus.call_sync(
        Some(BUS_NAME),
        PATH,
        INTERFACE,
        method,
        arguments,
        None,
        gio::DBusCallFlags::NONE,
        500,
        gio::Cancellable::NONE,
    )
    .ok()
}
