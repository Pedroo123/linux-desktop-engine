//! The window that opens on launch: pick a theme, link GitHub, or restore.

use std::{process::Command, rc::Rc};

use adw::prelude::*;
use gtk4::{gio, glib};

use super::{APP_ID, editor, pet_view::PetView, wallpaper};
use crate::{
    actions, bundle,
    config::{DockVisibility, Settings},
    github,
    paths::Dirs,
    platform,
    theme::{self, Theme},
};

pub struct Chooser {
    pub dirs: Dirs,
    pub window: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    cards: gtk4::FlowBox,
}

pub fn run() -> glib::ExitCode {
    let application = adw::Application::builder().application_id(APP_ID).build();
    application.connect_activate(|application| match application.active_window() {
        Some(window) => window.present(),
        None => build(application),
    });
    application.run_with_args::<&str>(&[])
}

fn build(application: &adw::Application) {
    let window = adw::ApplicationWindow::builder()
        .application(application)
        .title("Desktop Engine")
        .default_width(900)
        .default_height(760)
        .build();
    let cards = gtk4::FlowBox::new();
    cards.set_selection_mode(gtk4::SelectionMode::None);
    cards.set_max_children_per_line(3);
    cards.set_column_spacing(12);
    cards.set_row_spacing(12);
    cards.set_homogeneous(true);
    let chooser = Rc::new(Chooser {
        dirs: Dirs::from_env(),
        window: window.clone(),
        toasts: adw::ToastOverlay::new(),
        cards,
    });

    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 18);
    page.set_margin_top(18);
    page.set_margin_bottom(18);
    page.set_margin_start(18);
    page.set_margin_end(18);
    page.append(&chooser.cards);

    let github = adw::PreferencesGroup::new();
    github.set_title("GitHub (optional)");
    github.set_description(Some(
        "Adds your avatar, repositories and activity to the dock. Only public data; no login. Leave empty for no GitHub space.",
    ));
    let entry = adw::EntryRow::new();
    entry.set_title("Username");
    entry.set_show_apply_button(true);
    entry.set_text(&Settings::load(&chooser.dirs).ok().and_then(|s| s.github).unwrap_or_default());
    let weak = Rc::downgrade(&chooser);
    entry.connect_apply(move |entry| {
        if let Some(chooser) = weak.upgrade() {
            chooser.link_github(entry.text().trim());
        }
    });
    github.add(&entry);
    page.append(&github);
    page.append(&chooser.dock_group());

    let buttons = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    buttons.set_halign(gtk4::Align::Center);
    let button = |label: &str, class: Option<&str>, action: fn(&Rc<Chooser>)| {
        let button = gtk4::Button::with_label(label);
        if let Some(class) = class {
            button.add_css_class(class);
        }
        // The buttons own the chooser for as long as the window exists.
        let chooser = Rc::clone(&chooser);
        button.connect_clicked(move |_| action(&chooser));
        buttons.append(&button);
    };
    button("Create your own", Some("suggested-action"), |chooser| {
        editor::open(chooser, None)
    });
    button("Import theme…", None, Chooser::import);
    button("Restore my desktop", Some("destructive-action"), Chooser::restore);
    buttons.set_margin_top(10);
    buttons.set_margin_bottom(10);

    let scroller = gtk4::ScrolledWindow::new();
    scroller.set_child(Some(&page));
    chooser.toasts.set_child(Some(&scroller));
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&chooser.toasts));
    view.add_bottom_bar(&buttons);
    window.set_content(Some(&view));
    chooser.reload();
    window.present();
}

impl Chooser {
    pub fn toast(&self, message: &str) {
        let toast = adw::Toast::new(&glib::markup_escape_text(message));
        toast.set_timeout(6);
        self.toasts.add_toast(toast);
    }

    pub fn reload(self: &Rc<Self>) {
        while let Some(child) = self.cards.first_child() {
            self.cards.remove(&child);
        }
        for theme in theme::all(&self.dirs) {
            self.cards.insert(&self.card(&theme), -1);
        }
    }

    fn card(self: &Rc<Self>, theme: &Theme) -> gtk4::Box {
        let card = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        card.add_css_class("card");
        let preview = gtk4::Overlay::new();
        preview.set_child(Some(&wallpaper::widget(theme, || false)));
        preview.set_size_request(256, 144);
        if let Some(pet) = PetView::new(theme) {
            pet.view.set_halign(gtk4::Align::Center);
            pet.view.set_valign(gtk4::Align::End);
            preview.add_overlay(&pet.view);
        }
        card.append(&preview);

        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        row.set_margin_start(10);
        row.set_margin_end(10);
        row.set_margin_bottom(10);
        let name = gtk4::Label::new(Some(&theme.name));
        name.add_css_class("heading");
        name.set_hexpand(true);
        name.set_xalign(0.0);
        row.append(&name);
        if !theme::is_builtin(&theme.id) {
            let edit = gtk4::Button::from_icon_name("document-edit-symbolic");
            edit.set_tooltip_text(Some("Edit"));
            let weak = Rc::downgrade(self);
            let existing = theme.clone();
            edit.connect_clicked(move |_| {
                if let Some(chooser) = weak.upgrade() {
                    editor::open(&chooser, Some(existing.clone()));
                }
            });
            row.append(&edit);
        }
        let apply = gtk4::Button::with_label("Apply");
        let weak = Rc::downgrade(self);
        let id = theme.id.clone();
        apply.connect_clicked(move |_| {
            if let Some(chooser) = weak.upgrade() {
                chooser.apply(&id);
            }
        });
        row.append(&apply);
        card.append(&row);
        card
    }

    pub fn apply(&self, id: &str) {
        let result = platform::current(&self.dirs)
            .and_then(|platform| actions::apply(&self.dirs, platform.as_ref(), id));
        // The session is started even after a partial failure: the dock and
        // wallpaper do not depend on the colors.
        let started = Settings::load(&self.dirs).is_ok_and(|s| s.theme.as_deref() == Some(id))
            && start_session().is_ok();
        match result {
            Ok(()) if started => self.toast("Theme applied"),
            Ok(()) => self.toast("Theme applied, but the dock could not be started"),
            Err(error) => self.toast(&error.to_string()),
        }
    }

    fn restore(self: &Rc<Self>) {
        let result = platform::current(&self.dirs)
            .and_then(|platform| actions::restore(&self.dirs, platform.as_ref()));
        match result {
            Ok(()) => self.toast("Your desktop is back the way it was"),
            Err(error) => self.toast(&error.to_string()),
        }
    }

    fn dock_group(&self) -> adw::PreferencesGroup {
        const CHOICES: [(&str, DockVisibility); 3] = [
            ("Hide on fullscreen", DockVisibility::HideOnFullscreen),
            ("Auto-hide", DockVisibility::AutoHide),
            ("Always show", DockVisibility::AlwaysShow),
        ];
        let row = adw::ComboRow::builder()
            .title("Visibility")
            .subtitle("Auto-hide: touch the screen edge to bring the dock back")
            .model(&gtk4::StringList::new(&CHOICES.map(|c| c.0)))
            .build();
        let current = Settings::load(&self.dirs).map(|s| s.dock_visibility).unwrap_or_default();
        row.set_selected(CHOICES.iter().position(|c| c.1 == current).unwrap_or(0) as u32);
        let dirs = self.dirs.clone();
        let toasts = self.toasts.clone();
        row.connect_selected_notify(move |row| {
            let Some((_, visibility)) = CHOICES.get(row.selected() as usize) else { return };
            let saved = Settings::load(&dirs).and_then(|mut settings| {
                settings.dock_visibility = *visibility;
                settings.save(&dirs)
            });
            if let Err(error) = saved {
                toasts.add_toast(adw::Toast::new(&glib::markup_escape_text(&error.to_string())));
            }
        });
        let group = adw::PreferencesGroup::new();
        group.set_title("Dock");
        group.add(&row);
        group
    }

    fn link_github(&self, user: &str) {
        if !user.is_empty() && !github::valid_username(user) {
            self.toast("That is not a GitHub username");
            return;
        }
        let saved = Settings::load(&self.dirs).and_then(|mut settings| {
            settings.github = (!user.is_empty()).then(|| user.to_owned());
            settings.save(&self.dirs)
        });
        match saved {
            Ok(()) if user.is_empty() => self.toast("GitHub removed from the dock"),
            Ok(()) => self.toast("GitHub linked"),
            Err(error) => self.toast(&error.to_string()),
        }
    }

    fn import(self: &Rc<Self>) {
        let dialog = gtk4::FileDialog::builder().title("Import theme").build();
        let chooser = Rc::clone(self);
        dialog.open(Some(&self.window), gio::Cancellable::NONE, move |file| {
            let Some(path) = file.ok().and_then(|file| file.path()) else { return };
            match bundle::import(&chooser.dirs, &path) {
                Ok(theme) => {
                    chooser.reload();
                    chooser.toast(&format!("Imported {}", theme.name));
                }
                Err(error) => chooser.toast(&error.to_string()),
            }
        });
    }
}

fn start_session() -> std::io::Result<()> {
    let mut child = Command::new(std::env::current_exe()?).arg("--session").spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}
