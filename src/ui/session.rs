//! The running dock and wallpaper. It follows the saved settings and quits
//! once the desktop has been restored.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
    time::{Duration, Instant},
};

use adw::prelude::*;
use gtk4::{cairo, gdk, gio, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use super::{
    APP_ID,
    pet_view::PetView,
    pixel::animate,
    wallpaper,
    windows::{Source, Window},
};
use crate::{
    apps::{self, DesktopApp},
    config::{DockVisibility, Settings},
    github,
    paths::Dirs,
    platform::{self, Desktop},
    stats::{CpuTimes, Memory},
    theme::{self, Position, Theme},
};

const GAP: i32 = 8;
const TICK: Duration = Duration::from_millis(70);
const STATS: Duration = Duration::from_secs(2);
/// How long an auto-hidden dock waits after the pointer leaves.
const LINGER: Duration = Duration::from_millis(700);
/// The strip at the screen edge that brings a hidden dock back.
const REVEAL: i32 = 3;

struct Session {
    application: adw::Application,
    dirs: Dirs,
    source: Source,
    windows: RefCell<Vec<Window>>,
    shown: RefCell<Vec<gtk4::Window>>,
    applied: RefCell<Option<(Settings, Theme, usize)>>,
    css: gtk4::CssProvider,
}

pub fn run() -> glib::ExitCode {
    let application = adw::Application::builder()
        .application_id(format!("{APP_ID}.Session"))
        .build();
    let started = Rc::new(Cell::new(false));
    application.connect_activate(move |application| {
        // A second launch only needs the running one, which is already here.
        if started.replace(true) {
            return;
        }
        if Desktop::detect() == Desktop::Cosmic && !gtk4_layer_shell::is_supported() {
            eprintln!("this Wayland session does not offer layer-shell");
            return;
        }
        let session = Rc::new(Session {
            application: application.clone(),
            dirs: Dirs::from_env(),
            source: Source::connect(),
            windows: RefCell::default(),
            shown: RefCell::default(),
            applied: RefCell::default(),
            css: gtk4::CssProvider::new(),
        });
        if let Some(display) = gdk::Display::default() {
            gtk4::style_context_add_provider_for_display(
                &display,
                &session.css,
                gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
        let hold = application.hold();
        session.refresh();
        glib::timeout_add_local(Duration::from_secs(1), move || {
            let _keep_running = &hold;
            session.refresh();
            glib::ControlFlow::Continue
        });
    });
    application.run_with_args::<&str>(&[])
}

fn monitors() -> Vec<gdk::Monitor> {
    gdk::Display::default()
        .map(|display| display.monitors().iter::<gdk::Monitor>().flatten().collect())
        .unwrap_or_default()
}

impl Session {
    /// Rebuilds the surfaces when the theme, settings or monitors change.
    fn refresh(self: &Rc<Self>) {
        *self.windows.borrow_mut() = self.source.list();
        let settings = match Settings::load(&self.dirs) {
            Ok(settings) => settings,
            Err(error) => {
                eprintln!("cannot read settings: {error}");
                return;
            }
        };
        let Some(id) = settings.theme.clone() else {
            self.application.quit();
            return;
        };
        let Ok(theme) = theme::find(&self.dirs, &id) else {
            eprintln!("theme {id:?} no longer exists");
            self.application.quit();
            return;
        };
        let wanted = Some((settings.clone(), theme.clone(), monitors().len()));
        if *self.applied.borrow() == wanted {
            return;
        }
        *self.applied.borrow_mut() = wanted;
        for window in self.shown.take() {
            window.destroy();
        }
        self.css.load_from_string(&theme.dock_css());
        let mut shown: Vec<gtk4::Window> = monitors().iter().map(|m| self.wallpaper(&theme, m)).collect();
        shown.push(self.dock(&theme, &settings));
        for window in &shown {
            window.present();
        }
        *self.shown.borrow_mut() = shown;
    }

    fn surface(&self, title: &str) -> gtk4::Window {
        let window = gtk4::Window::builder()
            .application(&self.application)
            .title(title)
            .decorated(false)
            .build();
        window.add_css_class(title);
        window
    }

    fn wallpaper(self: &Rc<Self>, theme: &Theme, monitor: &gdk::Monitor) -> gtk4::Window {
        let window = self.surface("lde-wallpaper");
        let geometry = monitor.geometry();
        window.set_default_size(geometry.width(), geometry.height());
        if gtk4_layer_shell::is_supported() {
            window.init_layer_shell();
            window.set_namespace(Some("lde-wallpaper"));
            window.set_layer(Layer::Background);
            window.set_monitor(Some(monitor));
            window.set_keyboard_mode(KeyboardMode::None);
            window.set_exclusive_zone(-1);
            for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
                window.set_anchor(edge, true);
            }
        }
        let session = Rc::downgrade(self);
        window.set_child(Some(&wallpaper::widget(theme, move || {
            session
                .upgrade()
                .is_some_and(|s| s.windows.borrow().iter().any(|w| w.fullscreen))
        })));
        window
    }

    fn dock(self: &Rc<Self>, theme: &Theme, settings: &Settings) -> gtk4::Window {
        let position = theme.dock.position;
        let vertical = position.is_vertical();
        let (along, across) = if vertical {
            (gtk4::Orientation::Vertical, gtk4::Orientation::Horizontal)
        } else {
            (gtk4::Orientation::Horizontal, gtk4::Orientation::Vertical)
        };
        let window = self.surface("lde-dock");

        let dock = gtk4::Box::new(along, theme.dock.spacing as i32);
        dock.add_css_class("dock");
        let icons = gtk4::Box::new(along, theme.dock.spacing as i32);
        dock.append(&icons);
        dock.append(&gtk4::Separator::new(across));

        let pet = PetView::new(theme);
        let tray = gtk4::Box::new(along, theme.dock.spacing as i32);
        tray.append(&stats_label(vertical));
        let github = settings.github.as_ref().map(|user| self.github_button(user, theme.dock.icon_size as i32));
        if let Some(github) = &github {
            tray.append(github);
        }
        let paw = gtk4::Button::from_icon_name("user-home-symbolic");
        paw.set_tooltip_text(Some("Call the pet"));
        if let Some(pet) = &pet {
            let pet = pet.clone();
            paw.connect_clicked(move |_| pet.pet.borrow_mut().call());
            tray.append(&paw);
        }
        let preferences = gtk4::Button::from_icon_name("preferences-desktop-appearance-symbolic");
        preferences.set_tooltip_text(Some("Change theme"));
        preferences.connect_clicked(|_| {
            if let Err(error) = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).spawn()) {
                eprintln!("cannot open the theme chooser: {error}");
            }
        });
        tray.append(&preferences);
        dock.append(&tray);

        // The pet's lane lies on the side of the dock facing the screen.
        let lane = gtk4::Fixed::new();
        let layout = gtk4::Box::new(across, 0);
        let lane_first = matches!(position, Position::Bottom | Position::Right);
        if lane_first {
            layout.append(&lane);
            layout.append(&dock);
        } else {
            layout.append(&dock);
            layout.append(&lane);
        }
        if let Some(pet) = &pet {
            let (width, height) = pet.size();
            // Room to fly or hop.
            let depth = if vertical { width } else { height } + 12;
            if vertical {
                lane.set_size_request(depth, -1);
            } else {
                lane.set_size_request(-1, depth);
            }
            lane.put(&pet.view, 0.0, 0.0);
        }
        window.set_child(Some(&layout));

        let edge = match position {
            Position::Bottom => Edge::Bottom,
            Position::Top => Edge::Top,
            Position::Left => Edge::Left,
            Position::Right => Edge::Right,
        };
        if gtk4_layer_shell::is_supported() {
            window.init_layer_shell();
            window.set_namespace(Some("lde-dock"));
            window.set_layer(Layer::Top);
            window.set_keyboard_mode(KeyboardMode::OnDemand);
            window.set_anchor(edge, true);
            // An auto-hidden dock reaches the screen edge, so the pointer can
            // find it there; the gap is then drawn inside the window.
            if settings.dock_visibility == DockVisibility::AutoHide {
                match position {
                    Position::Bottom => layout.set_margin_bottom(GAP),
                    Position::Top => layout.set_margin_top(GAP),
                    Position::Left => layout.set_margin_start(GAP),
                    Position::Right => layout.set_margin_end(GAP),
                }
            } else {
                window.set_margin(edge, GAP);
            }
        }

        self.fill_apps(&icons, theme, pet.clone());
        let visibility = Visibility::new(self, &window, settings.dock_visibility, github);
        self.follow(&window, &dock, &paw, &lane, pet, position, visibility);
        window
    }

    /// Keeps the app icons in step with the favorites and open windows.
    fn fill_apps(self: &Rc<Self>, icons: &gtk4::Box, theme: &Theme, pet: Option<PetView>) {
        let installed = apps::discover();
        let favorites = platform::current(&self.dirs)
            .map(|platform| platform.favorites())
            .unwrap_or_default();
        let size = theme.dock.icon_size as i32;
        let orientation = icons.orientation();
        let session = Rc::downgrade(self);
        let buttons: RefCell<HashMap<String, gtk4::Button>> = RefCell::default();
        let order: RefCell<Vec<String>> = RefCell::default();
        let seen: RefCell<Option<HashSet<u32>>> = RefCell::default();

        let update = move |icons: &gtk4::Box| {
            let Some(session) = session.upgrade() else { return };
            let windows = session.windows.borrow().clone();

            // React when a new window appears.
            let ids: HashSet<u32> = windows.iter().map(|w| w.id).collect();
            if let Some(old) = seen.replace(Some(ids.clone()))
                && ids.difference(&old).next().is_some()
                && let Some(pet) = &pet
            {
                pet.pet.borrow_mut().bark();
            }

            let find = |app_id: &str| {
                installed.iter().find(|app| app.owns(app_id))
            };
            let mut wanted: Vec<&DesktopApp> = favorites.iter().filter_map(|id| find(id)).collect();
            for window in &windows {
                if let Some(app) = find(&window.app_id)
                    && !wanted.iter().any(|other| other.id == app.id)
                {
                    wanted.push(app);
                }
            }
            let names: Vec<String> = wanted.iter().map(|app| app.id.clone()).collect();
            if *order.borrow() != names {
                while let Some(child) = icons.first_child() {
                    icons.remove(&child);
                }
                buttons.borrow_mut().clear();
                for app in &wanted {
                    let button = app_button(app, size, orientation);
                    let app = (*app).clone();
                    let session = Rc::downgrade(&session);
                    let pet = pet.clone();
                    let id = app.id.clone();
                    button.connect_clicked(move |_| {
                        let Some(session) = session.upgrade() else { return };
                        let open = session
                            .windows
                            .borrow()
                            .iter()
                            .filter(|w| app.owns(&w.app_id))
                            .max_by_key(|w| w.active)
                            .cloned();
                        match open {
                            Some(window) => session.source.toggle(&window),
                            None => {
                                if let Err(error) = app.launch() {
                                    eprintln!("cannot start {}: {error}", app.name);
                                } else if let Some(pet) = &pet {
                                    pet.pet.borrow_mut().bark();
                                }
                            }
                        }
                    });
                    icons.append(&button);
                    buttons.borrow_mut().insert(id, button);
                }
                *order.borrow_mut() = names;
            }
            for app in wanted {
                if let Some(button) = buttons.borrow().get(&app.id) {
                    let mine: Vec<&Window> = windows.iter().filter(|w| app.owns(&w.app_id)).collect();
                    set_class(button, "running", !mine.is_empty());
                    set_class(button, "active", mine.iter().any(|w| w.active));
                }
            }
        };
        update(icons);
        animate(icons, Duration::from_millis(500), update);
    }

    /// Moves the pet and keeps clicks limited to the dock and the pet.
    #[allow(clippy::too_many_arguments)]
    fn follow(
        &self,
        window: &gtk4::Window,
        dock: &gtk4::Box,
        paw: &gtk4::Button,
        lane: &gtk4::Fixed,
        pet: Option<PetView>,
        position: Position,
        mut visibility: Visibility,
    ) {
        let vertical = position.is_vertical();
        let lane_first = matches!(position, Position::Bottom | Position::Right);
        let dock = dock.clone();
        let paw = paw.clone();
        let lane = lane.clone();
        let mut last = Instant::now();
        let mut region: Vec<[i32; 4]> = Vec::new();
        let mut zone = 0;
        animate(window, TICK, move |window| {
            let dt = last.elapsed().as_secs_f32().min(0.5);
            last = Instant::now();
            let bounds = |widget: &gtk4::Widget| {
                widget.compute_bounds(window).map(|b| {
                    [b.x() as i32, b.y() as i32, b.width().ceil() as i32, b.height().ceil() as i32]
                })
            };
            let mut clickable: Vec<[i32; 4]> = bounds(dock.upcast_ref()).into_iter().collect();
            if let Some(pet) = &pet
                && let Some(home) = paw.compute_bounds(&lane)
            {
                let (width, height) = pet.size();
                let (home, length) = if vertical {
                    (home.y() + home.height() / 2.0 - height as f32 / 2.0, height)
                } else {
                    (home.x() + home.width() / 2.0 - width as f32 / 2.0, width)
                };
                pet.pet.borrow_mut().set_track(home.max(0.0), (length / 4) as f32);
                let (along, lift) = pet.tick(dt);
                let depth = if vertical { lane.width() - width } else { lane.height() - height };
                let across = if lane_first { depth as f32 - lift } else { lift };
                let (x, y) = if vertical { (across, along) } else { (along, across) };
                lane.move_(&pet.view, x.into(), y.into());
                // At home the pet tucks into its icon.
                pet.view.set_opacity(if pet.is_home() && !pet.flies() { 0.95 } else { 1.0 });
                clickable.extend(bounds(pet.view.upcast_ref()));
            }
            let shown = visibility.update();
            if let Some(content) = window.child() {
                // A short fade in and out.
                let target = if shown { 1.0 } else { 0.0 };
                let opacity = content.opacity();
                content.set_opacity(opacity + (target - opacity).clamp(-0.25, 0.25));
            }
            let drawn = bounds(dock.upcast_ref()).unwrap_or_default();
            let auto = visibility.mode == DockVisibility::AutoHide;
            let edge_area = |thickness| edge_strip(&position, drawn, window.width(), window.height(), thickness);
            if !shown {
                clickable = if auto { vec![edge_area(Some(REVEAL))] } else { Vec::new() };
            } else if auto {
                // Includes the gap, or the pointer would "leave" on its way in.
                clickable.push(edge_area(None));
            }
            // Windows may cover the pet's lane, but not the dock itself.
            // The drawn size: `height()` would leave out padding and border.
            let thickness = if !shown || auto {
                0
            } else if vertical {
                drawn[2]
            } else {
                drawn[3]
            };
            if (clickable != region || thickness != zone)
                && let Some(surface) = window.surface()
            {
                let rectangles: Vec<cairo::RectangleInt> = clickable
                    .iter()
                    .map(|r| cairo::RectangleInt::new(r[0], r[1], r[2], r[3]))
                    .collect();
                surface.set_input_region(Some(&cairo::Region::create_rectangles(&rectangles)));
                window.queue_draw();
                region = clickable;
                zone = thickness;
                if window.is_layer_window() {
                    window.set_exclusive_zone(thickness);
                } else {
                    // Read by the GNOME extension to place the dock.
                    window.set_title(Some(&format!("lde-dock|{}|{thickness}", edge_name(&position))));
                }
            }
        });
    }

    fn github_button(&self, user: &str, size: i32) -> gtk4::MenuButton {
        let button = gtk4::MenuButton::new();
        button.set_tooltip_text(Some(&format!("GitHub: {user}")));
        let avatar = adw::Avatar::new(size * 3 / 4, Some(user), true);
        button.set_child(Some(&avatar));
        let popover = gtk4::Popover::new();
        popover.add_css_class("lde-popover");
        button.set_popover(Some(&popover));
        let content = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        content.append(&gtk4::Label::new(Some("Loading…")));
        popover.set_child(Some(&content));

        let dirs = self.dirs.clone();
        let user = user.to_owned();
        let load = move |content: gtk4::Box, avatar: adw::Avatar| {
            let (dirs, user) = (dirs.clone(), user.clone());
            glib::spawn_future_local(async move {
                let loaded = gio::spawn_blocking(move || {
                    let profile = github::load(&dirs, &user)?;
                    let picture = github::avatar(&profile).ok();
                    Ok::<_, crate::Error>((profile, picture))
                })
                .await;
                while let Some(child) = content.first_child() {
                    content.remove(&child);
                }
                match loaded {
                    Ok(Ok((profile, picture))) => {
                        if let Some(texture) = picture
                            .and_then(|bytes| gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes)).ok())
                        {
                            avatar.set_custom_image(Some(&texture));
                        }
                        fill_profile(&content, &profile);
                    }
                    Ok(Err(error)) => content.append(&gtk4::Label::new(Some(&format!("GitHub: {error}")))),
                    Err(_) => content.append(&gtk4::Label::new(Some("GitHub could not be loaded"))),
                }
            });
        };
        load(content.clone(), avatar.clone());
        let mut age = Instant::now();
        animate(&content, Duration::from_secs(60), move |content| {
            if age.elapsed() >= github::REFRESH {
                age = Instant::now();
                load(content.clone(), avatar.clone());
            }
        });
        button
    }
}

/// The area between the dock and the window's screen-side edge, or only the
/// outermost `thickness` pixels of it, spanning the length of the dock.
fn edge_strip(position: &Position, dock: [i32; 4], width: i32, height: i32, thickness: Option<i32>) -> [i32; 4] {
    let [x, y, w, h] = dock;
    match position {
        Position::Bottom => {
            let top = thickness.map_or(y, |t| height - t);
            [x, top, w, height - top]
        }
        Position::Top => [x, 0, w, thickness.unwrap_or(y + h)],
        Position::Left => [0, y, thickness.unwrap_or(x + w), h],
        Position::Right => {
            let left = thickness.map_or(x, |t| width - t);
            [left, y, width - left, h]
        }
    }
}

/// Decides whether the dock is on screen right now.
struct Visibility {
    mode: DockVisibility,
    session: std::rc::Weak<Session>,
    github: Option<gtk4::MenuButton>,
    pointer: Rc<Cell<bool>>,
    /// When the pointer, or the GitHub panel, was last in use.
    used: Instant,
}

impl Visibility {
    fn new(session: &Rc<Session>, window: &gtk4::Window, mode: DockVisibility, github: Option<gtk4::MenuButton>) -> Self {
        let pointer = Rc::new(Cell::new(false));
        let motion = gtk4::EventControllerMotion::new();
        let inside = Rc::clone(&pointer);
        motion.connect_enter(move |_, _, _| inside.set(true));
        let inside = Rc::clone(&pointer);
        motion.connect_leave(move |_| inside.set(false));
        window.add_controller(motion);
        // Starts visible for a moment, so it is clear where the dock lives.
        Self { mode, session: Rc::downgrade(session), github, pointer, used: Instant::now() + Duration::from_secs(2) }
    }

    fn update(&mut self) -> bool {
        match self.mode {
            DockVisibility::AlwaysShow => true,
            // Only the focused window counts: a fullscreen one on another
            // workspace does not cover anything.
            DockVisibility::HideOnFullscreen => !self
                .session
                .upgrade()
                .is_some_and(|s| s.windows.borrow().iter().any(|w| w.fullscreen && w.active)),
            DockVisibility::AutoHide => {
                if self.pointer.get() || self.github.as_ref().is_some_and(|button| button.is_active()) {
                    self.used = Instant::now();
                }
                Instant::now().saturating_duration_since(self.used) < LINGER
            }
        }
    }
}

fn stats_label(vertical: bool) -> gtk4::Label {
    let label = gtk4::Label::new(None);
    label.add_css_class("stats");
    label.set_width_chars(if vertical { 4 } else { 8 });
    let mut before = CpuTimes::read();
    let mut update = move |label: &gtk4::Label| {
        let now = CpuTimes::read();
        let cpu = now.zip(before).map(|(now, before)| now.percent_since(&before));
        before = now.or(before);
        let (Some(cpu), Some(memory)) = (cpu, Memory::read()) else { return };
        let ram = memory.percent();
        label.set_text(&if vertical {
            format!("CPU\n{cpu}%\nRAM\n{ram}%")
        } else {
            format!("CPU {cpu}%\nRAM {ram}%")
        });
        let gib = |kib: u64| kib as f64 / (1024.0 * 1024.0);
        label.set_tooltip_text(Some(&format!(
            "Memory: {:.1} of {:.1} GiB in use",
            gib(memory.used_kib),
            gib(memory.total_kib)
        )));
    };
    update(&label);
    animate(&label, STATS, update);
    label
}

fn edge_name(position: &Position) -> &'static str {
    match position {
        Position::Bottom => "bottom",
        Position::Top => "top",
        Position::Left => "left",
        Position::Right => "right",
    }
}

fn set_class(widget: &gtk4::Button, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

fn app_button(app: &DesktopApp, size: i32, orientation: gtk4::Orientation) -> gtk4::Button {
    let image = match &app.icon {
        Some(icon) if icon.starts_with('/') => gtk4::Image::from_file(icon),
        Some(icon) => gtk4::Image::from_icon_name(icon),
        None => gtk4::Image::from_icon_name("application-x-executable"),
    };
    image.set_pixel_size(size);
    let indicator = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    indicator.add_css_class("indicator");
    indicator.set_halign(gtk4::Align::Center);
    indicator.set_valign(gtk4::Align::Center);
    let across = if orientation == gtk4::Orientation::Vertical {
        gtk4::Orientation::Horizontal
    } else {
        gtk4::Orientation::Vertical
    };
    let content = gtk4::Box::new(across, 2);
    content.append(&image);
    content.append(&indicator);
    let button = gtk4::Button::new();
    button.set_child(Some(&content));
    button.set_tooltip_text(Some(&app.name));
    button
}

fn fill_profile(content: &gtk4::Box, profile: &github::Profile) {
    let title = profile.name.as_deref().unwrap_or(&profile.login);
    content.append(&gtk4::LinkButton::with_label(&profile.url, title));
    let heading = |text: &str| {
        let label = gtk4::Label::new(Some(text));
        label.add_css_class("heading");
        label.set_xalign(0.0);
        label
    };
    content.append(&heading("Repositories"));
    for repo in &profile.repos {
        let link = gtk4::LinkButton::with_label(&repo.url, &format!("{}  ★{}", repo.name, repo.stars));
        link.set_tooltip_text(Some(&repo.description).filter(|d| !d.is_empty()).map(String::as_str));
        link.set_halign(gtk4::Align::Start);
        content.append(&link);
    }
    content.append(&heading("Recent activity"));
    for line in profile.activity.iter().take(6) {
        let label = gtk4::Label::new(Some(line));
        label.set_xalign(0.0);
        content.append(&label);
    }
}
