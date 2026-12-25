# Linux Desktop Engine

Seasonal themes for the **COSMIC** and **GNOME** desktops on Debian-based
distributions: a moving wallpaper, a matching palette and a dock with a small
companion that strolls along it.

| Theme  | Wallpaper            | Companion           |
|--------|----------------------|---------------------|
| Summer | a beach              | a dog               |
| Winter | a snowy street       | a dog with a beanie |
| Spring | a sunflower yard     | a bee               |

You can also create your own: colors, dock layout, pet sprite sheet, and a
wallpaper made from a video, a GIF or layered PNGs. Themes export as zip files.
An optional GitHub username adds your avatar, repositories and activity to the
dock (public data only, no login).

**Status:** in development. COSMIC is the primary target. The GNOME extension
and the Flatpak manifest have not been tested yet.

## Install

There is no published release yet, so build the package yourself. You need
Rust 1.92 or newer ([rustup](https://rustup.rs)) and, on Ubuntu / Pop!_OS
24.04:

```sh
sudo apt install git libgtk-4-dev libadwaita-1-dev libgtk-4-media-gstreamer \
  libwayland-dev wayland-protocols meson ninja-build
```

Then, in a clone of this repository:

```sh
packaging/debian/build-deb.sh
sudo apt install ./dist/linux-desktop-engine_*.deb
```

Open **Desktop Engine** from your applications and pick a theme. On GNOME, log
out and in once first so the Shell extension is found.

### Uninstall

Restore your desktop **before** removing the package:

```sh
linux-desktop-engine --restore
sudo apt remove linux-desktop-engine
```

## Run from source and contribute

See [CONTRIBUTING.md](CONTRIBUTING.md) for running locally, testing and sending
pull requests.

## Command line

```
linux-desktop-engine              open the theme chooser
linux-desktop-engine --list       list themes
linux-desktop-engine --apply ID   apply a theme
linux-desktop-engine --restore    put the desktop back the way it was
```

## What gets changed

Before the first change the original files are copied to
`~/.local/state/linux-desktop-engine/`. **Restore my desktop** puts them back.

- COSMIC: `CosmicTheme.*` settings and the panel list (to hide the COSMIC dock).
- GNOME: `gtk.css`, color scheme and accent, and the Ubuntu dock extension.
- Both: a login entry in `~/.config/autostart/`.
