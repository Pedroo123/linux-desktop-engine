//! The GitHub tray button and the panel it opens.

use std::{process::Command, time::Instant};

use adw::prelude::*;
use gtk4::{gdk, gio, glib, pango};

use super::pixel::animate;
use crate::{github, paths, paths::Dirs, tuning};

const WIDTH: i32 = 300;

pub fn button(dirs: &Dirs, user: &str, size: i32) -> gtk4::MenuButton {
    let button = gtk4::MenuButton::new();
    button.set_tooltip_text(Some(&format!("GitHub: {user}")));
    let avatar = adw::Avatar::new(size * 3 / 4, Some(user), true);
    button.set_child(Some(&avatar));
    let popover = gtk4::Popover::new();
    popover.add_css_class("lde-popover");
    button.set_popover(Some(&popover));
    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    content.set_size_request(WIDTH, -1);
    content.append(&gtk4::Label::new(Some("Loading…")));
    popover.set_child(Some(&content));

    let dirs = dirs.clone();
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
                    let texture = picture
                        .and_then(|bytes| gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes)).ok());
                    avatar.set_custom_image(texture.as_ref());
                    fill(&content, &profile, texture.as_ref());
                }
                Ok(Err(error)) => content.append(&text(&format!("GitHub could not be reached: {error}"), "lde-small")),
                Err(_) => content.append(&text("GitHub could not be loaded", "lde-small")),
            }
        });
    };
    load(content.clone(), avatar.clone());
    let mut age = Instant::now();
    animate(&content, std::time::Duration::from_secs(60), move |content| {
        if age.elapsed() >= github::REFRESH {
            age = Instant::now();
            load(content.clone(), avatar.clone());
        }
    });
    button
}

/// A left-aligned line that is cut short rather than widening the panel.
fn text(content: &str, class: &str) -> gtk4::Label {
    let label = gtk4::Label::new(Some(content));
    label.add_css_class(class);
    label.set_xalign(0.0);
    label.set_hexpand(true);
    label.set_ellipsize(pango::EllipsizeMode::End);
    label.set_max_width_chars(1);
    label
}

fn row() -> gtk4::Box {
    gtk4::Box::new(gtk4::Orientation::Horizontal, 10)
}

fn column() -> gtk4::Box {
    gtk4::Box::new(gtk4::Orientation::Vertical, 1)
}

fn link(child: &impl IsA<gtk4::Widget>, class: &str, url: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class(class);
    button.set_child(Some(child));
    let url = url.to_owned();
    button.connect_clicked(move |_| open(&url));
    button
}

/// Opens a page in the browser, which must not inherit our tuning variables.
fn open(url: &str) {
    if !github::is_github_page(url) {
        return;
    }
    if paths::in_flatpak() {
        gtk4::UriLauncher::new(url).launch(gtk4::Window::NONE, gio::Cancellable::NONE, |_| {});
        return;
    }
    match tuning::clean(&mut Command::new("xdg-open")).arg(url).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(error) => eprintln!("cannot open {url}: {error}"),
    }
}

fn fill(content: &gtk4::Box, profile: &github::Profile, picture: Option<&gdk::Texture>) {
    let name = profile.name.as_deref().unwrap_or(&profile.login);
    let header = row();
    let avatar = adw::Avatar::new(52, Some(name), true);
    avatar.set_custom_image(picture);
    header.append(&avatar);
    let who = column();
    who.set_valign(gtk4::Align::Center);
    who.append(&text(name, "title-4"));
    who.append(&text(&format!("@{}", profile.login), "lde-small"));
    who.append(&text(
        &format!("{} repositories · {} followers", profile.public_repos, profile.followers),
        "lde-small",
    ));
    header.append(&who);
    content.append(&header);

    content.append(&text("REPOSITORIES", "lde-section"));
    for repo in &profile.repos {
        let card = column();
        let top = row();
        top.append(&text(&repo.name, "heading"));
        let stars = gtk4::Label::new(Some(&format!("★ {}", repo.stars)));
        stars.add_css_class("lde-stars");
        top.append(&stars);
        card.append(&top);
        let about: Vec<&str> = [repo.language.as_str(), repo.description.as_str()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect();
        if !about.is_empty() {
            card.append(&text(&about.join(" · "), "lde-small"));
        }
        let button = link(&card, "lde-card", &repo.url);
        if !repo.description.is_empty() {
            button.set_tooltip_text(Some(&repo.description));
        }
        content.append(&button);
    }

    content.append(&text("RECENT ACTIVITY", "lde-section"));
    let mut lines = profile.activity.clone();
    lines.dedup();
    if lines.is_empty() {
        content.append(&text("No recent public activity", "lde-small"));
    }
    for line in lines.iter().take(5) {
        let entry = row();
        let dot = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        dot.add_css_class("lde-dot");
        dot.set_valign(gtk4::Align::Center);
        entry.append(&dot);
        entry.append(&text(line, "lde-small"));
        content.append(&entry);
    }

    let label = gtk4::Label::new(Some("Open profile on GitHub"));
    content.append(&link(&label, "lde-open", &profile.url));
}
