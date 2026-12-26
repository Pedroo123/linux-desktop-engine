# Linux Desktop Engine

Seasonal themes for the **COSMIC** and **GNOME** desktops on Debian-based
distributions: a moving wallpaper, a matching palette and a dock with a small
companion that strolls along it.

## Themes

### Summer

A beach with rolling waves, and a dog that leaves its tray icon for a stroll.

![Summer theme: moving beach wallpaper and a dog walking above the dock](docs/media/summer.gif)

### Winter

A snowy street with lit windows, and the same dog wearing a beanie.

![Winter theme: snow falling on a street and a dog with a beanie above the dock](docs/media/winter.gif)

### Spring

A sunflower yard, and a bee that flies above the dock and back home.

![Spring theme: swaying sunflowers and a bee flying above the dock](docs/media/spring.gif)

The house button in the dock calls the companion out or sends it back.

## Choose a theme

Open the app, pick a season and press **Apply**. **Restore my desktop** undoes
it.

![Theme chooser with the three seasons, the GitHub username field and the restore button](docs/media/chooser.png)

## GitHub in your dock

Type a username to add its avatar to the dock. Click it to see repositories and
recent activity. Only public data is read, with no login; leave the field empty
and the dock has no GitHub space. GitHub allows 60 such requests per hour from
one address, so the panel can show an error for a while if that is used up.

![GitHub panel open above the dock](docs/media/github.png)

## Create your own

Change the colors, the dock layout and the pet (including your own sprite
sheet), and make a moving wallpaper from a video, a GIF or layered PNGs. Themes
export as zip files.

| Colors | Dock, pet and wallpaper |
|--------|-------------------------|
| ![Theme editor showing the color settings](docs/media/editor-colors.png) | ![Theme editor showing the pet and wallpaper settings](docs/media/editor-pet.png) |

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
