//! "Create your own": colors, dock, pet and a moving wallpaper.

use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

use adw::prelude::*;
use gtk4::{gdk, gio};

use super::{chooser::Chooser, pet_view::PetView, wallpaper};
use crate::{
    bundle,
    theme::{self, Layer, Particles, PetKind, Position, SceneKind, Theme, WallpaperSpec},
};

const POSITIONS: [(&str, Position); 4] = [
    ("Bottom", Position::Bottom),
    ("Top", Position::Top),
    ("Left", Position::Left),
    ("Right", Position::Right),
];
const PETS: [(&str, PetKind, bool); 8] = [
    ("Dog", PetKind::Dog, false),
    ("Dog with a beanie", PetKind::Dog, true),
    ("Bee", PetKind::Bee, false),
    ("Cat", PetKind::Cat, false),
    ("Bunny", PetKind::Bunny, false),
    ("Ghost", PetKind::Ghost, false),
    ("My sprite sheet", PetKind::Sheet, false),
    ("No pet", PetKind::None, false),
];
const WALLPAPERS: [&str; 5] = ["Beach", "Snowy street", "Sunflower yard", "Video or GIF", "PNG layers"];
const PARTICLES: [(&str, Option<Particles>); 4] = [
    ("None", None),
    ("Snow", Some(Particles::Snow)),
    ("Petals", Some(Particles::Petals)),
    ("Bubbles", Some(Particles::Bubbles)),
];

struct Editor {
    theme: RefCell<Theme>,
    /// Files picked outside the theme folder, copied in on save.
    picked: RefCell<Vec<(String, PathBuf)>>,
    preview: gtk4::Overlay,
    layers: adw::PreferencesGroup,
    layer_rows: RefCell<Vec<adw::ActionRow>>,
    window: adw::Window,
}

pub fn open(chooser: &Rc<Chooser>, existing: Option<Theme>) {
    let theme = existing.unwrap_or_else(|| {
        let mut theme = theme::all(&chooser.dirs).remove(0);
        theme.id = String::new();
        theme.name = "My theme".into();
        theme.root = PathBuf::new();
        theme
    });
    let window = adw::Window::builder()
        .title("Create your own")
        .default_width(620)
        .default_height(760)
        .modal(true)
        .transient_for(&chooser.window)
        .build();
    let editor = Rc::new(Editor {
        theme: RefCell::new(theme.clone()),
        picked: RefCell::default(),
        preview: gtk4::Overlay::new(),
        layers: adw::PreferencesGroup::new(),
        layer_rows: RefCell::default(),
        window: window.clone(),
    });
    editor.preview.set_size_request(384, 216);
    editor.preview.set_halign(gtk4::Align::Center);

    let page = adw::PreferencesPage::new();

    let general = adw::PreferencesGroup::new();
    let name = adw::EntryRow::new();
    name.set_title("Name");
    name.set_text(&theme.name);
    let target = Rc::clone(&editor);
    name.connect_changed(move |row| target.theme.borrow_mut().name = row.text().to_string());
    general.add(&name);
    page.add(&general);

    let colors = adw::PreferencesGroup::new();
    colors.set_title("Colors");
    type Field = fn(&mut theme::Palette) -> &mut String;
    let fields: [(&str, Field); 5] = [
        ("Background", |p| &mut p.background),
        ("Surface and dock", |p| &mut p.surface),
        ("Text", |p| &mut p.text),
        ("Accent", |p| &mut p.accent),
        ("Second accent", |p| &mut p.accent_alt),
    ];
    for (title, field) in fields {
        let current = Theme::color(field(&mut editor.theme.borrow_mut().palette));
        let button = gtk4::ColorDialogButton::new(Some(gtk4::ColorDialog::builder().with_alpha(false).build()));
        button.set_rgba(&gdk::RGBA::new(
            f32::from(current.0) / 255.0,
            f32::from(current.1) / 255.0,
            f32::from(current.2) / 255.0,
            1.0,
        ));
        button.set_valign(gtk4::Align::Center);
        let target = Rc::clone(&editor);
        button.connect_rgba_notify(move |button| {
            let c = button.rgba();
            let byte = |v: f32| (v * 255.0).round() as u8;
            *field(&mut target.theme.borrow_mut().palette) =
                crate::color::Rgba(byte(c.red()), byte(c.green()), byte(c.blue()), 255).hex();
        });
        let row = adw::ActionRow::builder().title(title).build();
        row.add_suffix(&button);
        colors.add(&row);
    }
    page.add(&colors);

    let dock = adw::PreferencesGroup::new();
    dock.set_title("Dock");
    let position = POSITIONS.iter().position(|(_, p)| *p == theme.dock.position).unwrap_or(0);
    let target = Rc::clone(&editor);
    dock.add(&combo("Position", &POSITIONS.map(|p| p.0), position, move |index| {
        target.theme.borrow_mut().dock.position = POSITIONS[index].1;
    }));
    type Setter = fn(&mut Theme, f64);
    let numbers: [(&str, f64, f64, f64, f64, Setter); 4] = [
        ("Icon size", 16.0, 128.0, 2.0, theme.dock.icon_size.into(), |t, v| t.dock.icon_size = v as u32),
        ("Spacing", 0.0, 64.0, 1.0, theme.dock.spacing.into(), |t, v| t.dock.spacing = v as u32),
        ("Corner radius", 0.0, 64.0, 1.0, theme.dock.radius.into(), |t, v| t.dock.radius = v as u32),
        ("Opacity (%)", 10.0, 100.0, 1.0, (theme.dock.opacity * 100.0).round().into(), |t, v| {
            t.dock.opacity = v as f32 / 100.0
        }),
    ];
    for (title, low, high, step, value, set) in numbers {
        let row = adw::SpinRow::with_range(low, high, step);
        row.set_title(title);
        row.set_value(value);
        let target = Rc::clone(&editor);
        row.connect_value_notify(move |row| set(&mut target.theme.borrow_mut(), row.value()));
        dock.add(&row);
    }
    page.add(&dock);

    let pet = adw::PreferencesGroup::new();
    pet.set_title("Pet");
    pet.set_description(Some(
        "A sprite sheet is a PNG with equally wide frames side by side, facing right: sitting, standing, stepping.",
    ));
    let current = PETS
        .iter()
        .position(|(_, kind, beanie)| *kind == theme.pet.kind && *beanie == theme.pet.beanie)
        .unwrap_or(0);
    let target = Rc::clone(&editor);
    pet.add(&combo("Companion", &PETS.map(|p| p.0), current, move |index| {
        {
            let mut theme = target.theme.borrow_mut();
            (theme.pet.kind, theme.pet.beanie) = (PETS[index].1, PETS[index].2);
        }
        if PETS[index].1 == PetKind::Sheet && target.theme.borrow().pet.sheet.is_none() {
            let editor = Rc::clone(&target);
            target.pick("Choose a sprite sheet", "image/png", move |asset| {
                let mut theme = editor.theme.borrow_mut();
                theme.pet.sheet = Some(asset);
                theme.pet.frames = theme.pet.frames.max(3);
            });
        }
    }));
    let frames = adw::SpinRow::with_range(1.0, 12.0, 1.0);
    frames.set_title("Frames in the sheet");
    frames.set_value(theme.pet.frames.max(3).into());
    let target = Rc::clone(&editor);
    frames.connect_value_notify(move |row| target.theme.borrow_mut().pet.frames = row.value() as u32);
    pet.add(&frames);
    page.add(&pet);

    let wall = adw::PreferencesGroup::new();
    wall.set_title("Moving wallpaper");
    let current = match &theme.wallpaper {
        WallpaperSpec::Scene { scene: SceneKind::Beach } => 0,
        WallpaperSpec::Scene { scene: SceneKind::Snow } => 1,
        WallpaperSpec::Scene { scene: SceneKind::Sunflower } => 2,
        WallpaperSpec::Video { .. } => 3,
        WallpaperSpec::Layers { .. } => 4,
    };
    let target = Rc::clone(&editor);
    wall.add(&combo("Source", &WALLPAPERS, current, move |index| {
        let scene = [SceneKind::Beach, SceneKind::Snow, SceneKind::Sunflower];
        match index {
            0..=2 => target.set_wallpaper(WallpaperSpec::Scene { scene: scene[index] }),
            3 => {
                let editor = Rc::clone(&target);
                target.pick("Choose a video or GIF", "video/*;image/gif", move |path| {
                    editor.set_wallpaper(WallpaperSpec::Video { path });
                });
            }
            _ => target.set_wallpaper(WallpaperSpec::Layers { layers: Vec::new(), particles: None }),
        }
    }));
    page.add(&wall);
    editor.layers.set_title("Layers (bottom first)");
    let add = gtk4::Button::from_icon_name("list-add-symbolic");
    add.set_tooltip_text(Some("Add a PNG layer"));
    add.add_css_class("flat");
    let target = Rc::clone(&editor);
    add.connect_clicked(move |_| {
        let editor = Rc::clone(&target);
        target.pick("Choose a PNG layer", "image/png", move |image| {
            if let WallpaperSpec::Layers { layers, .. } = &mut editor.theme.borrow_mut().wallpaper {
                layers.push(Layer { image, scroll: 0.0, sway: 0.0 });
            }
            editor.show_layers();
        });
    });
    editor.layers.set_header_suffix(Some(&add));
    let particles = match &theme.wallpaper {
        WallpaperSpec::Layers { particles, .. } => *particles,
        _ => None,
    };
    let current = PARTICLES.iter().position(|(_, p)| *p == particles).unwrap_or(0);
    let target = Rc::clone(&editor);
    editor.layers.add(&combo("Effect", &PARTICLES.map(|p| p.0), current, move |index| {
        if let WallpaperSpec::Layers { particles, .. } = &mut target.theme.borrow_mut().wallpaper {
            *particles = PARTICLES[index].1;
        }
    }));
    page.add(&editor.layers);
    editor.show_layers();

    let body = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    body.append(&editor.preview);
    page.set_vexpand(true);
    body.append(&page);

    let header = adw::HeaderBar::new();
    let preview = gtk4::Button::with_label("Preview");
    let target = Rc::clone(&editor);
    preview.connect_clicked(move |_| target.show_preview());
    header.pack_start(&preview);
    let save = gtk4::Button::with_label("Save");
    save.add_css_class("suggested-action");
    let target = Rc::clone(&editor);
    let owner = Rc::clone(chooser);
    save.connect_clicked(move |_| match target.save(&owner) {
        Ok(()) => {
            owner.reload();
            owner.toast("Theme saved");
            target.window.close();
        }
        Err(error) => owner.toast(&error.to_string()),
    });
    header.pack_end(&save);
    let export = gtk4::Button::with_label("Export…");
    let target = Rc::clone(&editor);
    let owner = Rc::clone(chooser);
    export.connect_clicked(move |_| {
        if let Err(error) = target.save(&owner) {
            owner.toast(&error.to_string());
            return;
        }
        owner.reload();
        let theme = target.theme.borrow().clone();
        let dialog = gtk4::FileDialog::builder()
            .title("Export theme")
            .initial_name(format!("{}.zip", theme.id))
            .build();
        let owner = Rc::clone(&owner);
        dialog.save(Some(&target.window), gio::Cancellable::NONE, move |file| {
            if let Some(path) = file.ok().and_then(|file| file.path())
                && let Err(error) = bundle::export(&theme, &path)
            {
                owner.toast(&error.to_string());
            }
        });
    });
    header.pack_end(&export);

    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(&body));
    window.set_content(Some(&view));
    editor.show_preview();
    window.present();
}

fn combo(title: &str, choices: &[&str], selected: usize, changed: impl Fn(usize) + 'static) -> adw::ComboRow {
    let row = adw::ComboRow::builder()
        .title(title)
        .model(&gtk4::StringList::new(choices))
        .build();
    row.set_selected(selected as u32);
    let count = choices.len();
    row.connect_selected_notify(move |row| {
        let index = row.selected() as usize;
        if index < count {
            changed(index);
        }
    });
    row
}

impl Editor {
    fn set_wallpaper(self: &Rc<Self>, spec: WallpaperSpec) {
        self.theme.borrow_mut().wallpaper = spec;
        self.show_layers();
        self.show_preview();
    }

    /// Asks for a file and hands back the name it will have inside the theme.
    fn pick(self: &Rc<Self>, title: &str, mime_types: &str, done: impl Fn(String) + 'static) {
        let filter = gtk4::FileFilter::new();
        filter.set_name(Some(title));
        for mime in mime_types.split(';') {
            filter.add_mime_type(mime);
        }
        let dialog = gtk4::FileDialog::builder().title(title).default_filter(&filter).build();
        let editor = Rc::clone(self);
        dialog.open(Some(&self.window), gio::Cancellable::NONE, move |file| {
            let Some(path) = file.ok().and_then(|file| file.path()) else { return };
            let extension = path
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .filter(|e| e.bytes().all(|b| b.is_ascii_alphanumeric()))
                .unwrap_or_default();
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis());
            let name = format!("asset-{stamp}.{extension}");
            editor.picked.borrow_mut().push((name.clone(), path));
            done(name);
            editor.show_preview();
        });
    }

    /// The theme with picked files pointed at where they currently are.
    fn show_preview(&self) {
        let mut theme = self.theme.borrow().clone();
        // Unsaved files live elsewhere, so preview through a scratch folder of links.
        let scratch = std::env::temp_dir().join(format!("lde-preview-{}", std::process::id()));
        if !self.picked.borrow().is_empty() {
            let _ = std::fs::remove_dir_all(&scratch);
            if std::fs::create_dir_all(&scratch).is_ok() {
                self.collect_assets(&theme.root, &scratch);
                theme.root = scratch;
            }
        }
        self.preview.set_child(Some(&wallpaper::widget(&theme, || false)));
        let pets: Vec<gtk4::Widget> = {
            let mut found = Vec::new();
            let mut child = self.preview.first_child();
            while let Some(widget) = child {
                child = widget.next_sibling();
                if widget.has_css_class("preview-pet") {
                    found.push(widget);
                }
            }
            found
        };
        for pet in pets {
            self.preview.remove_overlay(&pet);
        }
        if let Some(pet) = PetView::new(&theme) {
            pet.view.add_css_class("preview-pet");
            pet.view.set_halign(gtk4::Align::Center);
            pet.view.set_valign(gtk4::Align::End);
            self.preview.add_overlay(&pet.view);
        }
    }

    fn collect_assets(&self, old_root: &Path, destination: &Path) {
        for (name, source) in self.picked.borrow().iter() {
            let _ = std::os::unix::fs::symlink(source, destination.join(name));
        }
        for entry in std::fs::read_dir(old_root).into_iter().flatten().flatten() {
            let _ = std::os::unix::fs::symlink(entry.path(), destination.join(entry.file_name()));
        }
    }

    fn show_layers(self: &Rc<Self>) {
        for row in self.layer_rows.take() {
            self.layers.remove(&row);
        }
        let layers = match &self.theme.borrow().wallpaper {
            WallpaperSpec::Layers { layers, .. } => Some(layers.clone()),
            _ => None,
        };
        self.layers.set_visible(layers.is_some());
        for (index, layer) in layers.into_iter().flatten().enumerate() {
            let shown = self
                .picked
                .borrow()
                .iter()
                .find(|(name, _)| *name == layer.image)
                .and_then(|(_, path)| path.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_else(|| layer.image.clone());
            let row = adw::ActionRow::new();
            row.set_title(&gtk4::glib::markup_escape_text(&shown));
            row.set_subtitle("Scroll speed · sway");
            for (value, low, is_scroll) in [(layer.scroll, -60.0, true), (layer.sway, 0.0, false)] {
                let spin = gtk4::SpinButton::with_range(low, 60.0, 1.0);
                spin.set_value(value.into());
                spin.set_valign(gtk4::Align::Center);
                let editor = Rc::downgrade(self);
                spin.connect_value_changed(move |spin| {
                    let Some(editor) = editor.upgrade() else { return };
                    if let WallpaperSpec::Layers { layers, .. } = &mut editor.theme.borrow_mut().wallpaper
                        && let Some(layer) = layers.get_mut(index)
                    {
                        let value = spin.value() as f32;
                        if is_scroll { layer.scroll = value } else { layer.sway = value }
                    }
                });
                row.add_suffix(&spin);
            }
            let remove = gtk4::Button::from_icon_name("user-trash-symbolic");
            remove.set_valign(gtk4::Align::Center);
            remove.add_css_class("flat");
            let editor = Rc::downgrade(self);
            remove.connect_clicked(move |_| {
                let Some(editor) = editor.upgrade() else { return };
                if let WallpaperSpec::Layers { layers, .. } = &mut editor.theme.borrow_mut().wallpaper {
                    layers.remove(index);
                }
                editor.show_layers();
                editor.show_preview();
            });
            row.add_suffix(&remove);
            self.layers.add(&row);
            self.layer_rows.borrow_mut().push(row);
        }
    }

    fn save(&self, chooser: &Chooser) -> crate::Result<()> {
        let mut theme = self.theme.borrow().clone();
        if theme.id.is_empty() {
            let base = theme::slug(&theme.name);
            theme.id = base.clone();
            let mut n = 2;
            while chooser.dirs.user_themes().join(&theme.id).exists() {
                theme.id = format!("{}-{n}", &base[..base.len().min(60)]);
                n += 1;
            }
        }
        if theme.pet.kind != PetKind::Sheet {
            theme.pet.sheet = None;
        }
        theme.validate()?;
        let folder = chooser.dirs.user_themes().join(&theme.id);
        std::fs::create_dir_all(&folder)?;
        for (name, source) in self.picked.borrow().iter() {
            std::fs::copy(source, folder.join(name))?;
        }
        theme.save(&chooser.dirs)?;
        self.picked.borrow_mut().clear();
        *self.theme.borrow_mut() = theme;
        Ok(())
    }
}
