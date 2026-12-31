# Linux Desktop Engine: animated wallpapers and a pet dock for your desktop

[![Latest release](https://img.shields.io/github/v/release/Pedroo123/linux-desktop-engine)](https://github.com/Pedroo123/linux-desktop-engine/releases/latest)
[![License: Apache-2.0](https://img.shields.io/github/license/Pedroo123/linux-desktop-engine)](LICENSE)
[![Stars](https://img.shields.io/github/stars/Pedroo123/linux-desktop-engine?style=flat)](https://github.com/Pedroo123/linux-desktop-engine/stargazers)
![Built with Rust and GTK4](https://img.shields.io/badge/built%20with-Rust%20%2B%20GTK4-b7410e)
![Desktops: COSMIC and GNOME](https://img.shields.io/badge/desktop-COSMIC%20%7C%20GNOME-48b9c7)

![A custom theme: an animated video wallpaper with a slim dock, the dog in a beanie, CPU and RAM readings and a GitHub avatar](docs/media/showcase.png)

*A custom theme made with **Create your own**: a video wallpaper and a slim dock.*

**Linux desktop customization in one click.** Seasonal themes for the
**COSMIC** (Pop!_OS) and **GNOME** desktops on Debian-based distributions: a
live, moving wallpaper, a matching color palette and a dock with a little pixel
art pet that strolls along it.

[Download](https://github.com/Pedroo123/linux-desktop-engine/releases/latest) ·
[Themes](#themes) · [Create your own](#create-your-own) ·
[Contribute](CONTRIBUTING.md)

If it makes your desktop a bit happier, please
[give the repository a star](https://github.com/Pedroo123/linux-desktop-engine) ⭐.
It helps other people find it.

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

## Your dock

The dock shows how busy the processor is, how much memory is in use and how
full the disk is, updated every two seconds. Hover over it to see the amounts.

Under **Dock → Visibility** in the app, choose when it is on screen:

| Setting | Behavior |
|---------|----------|
| Hide on fullscreen (default) | Gets out of the way of a fullscreen app |
| Auto-hide | Stays hidden until the pointer touches its screen edge |
| Always show | Never hides itself |

A maximized window is not fullscreen: it stops at the dock. Use **Auto-hide**
to give maximized windows the whole screen.

Under **Dock → Companion**, keep the theme's pet, pick a dog, cat, bunny,
ghost or bee for every theme, or hide it.

## Saving memory

Turn on **Performance → Low memory mode** to keep the wallpaper still and draw
without the graphics card. Video wallpapers are switched off in this mode, so
your own desktop wallpaper shows instead; GIFs show their first frame.

Measured on one COSMIC machine with an AMD card:

| Theme | Normal | Low memory mode |
|-------|--------|-----------------|
| Built-in | about 150 MB | about 90 MB |
| 1080p video wallpaper | up to 235 MB | about 70 MB |

The trade-off: animating the pet without the graphics card takes more processor
time (about 10–15% of one core, against 2% for a built-in theme normally). A
video wallpaper in normal mode is by far the heaviest choice, at more than half
a core.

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

Download the `.deb` from the
[latest release](https://github.com/Pedroo123/linux-desktop-engine/releases/latest)
and install it:

```sh
sudo apt install ./linux-desktop-engine_*_amd64.deb
```

Open **Desktop Engine** from your applications and pick a theme. On GNOME, log
out and in once first so the Shell extension is found.

### Build the package yourself

You need Rust 1.92 or newer ([rustup](https://rustup.rs)) and, on Ubuntu /
Pop!_OS 24.04:

```sh
sudo apt install git libgtk-4-dev libadwaita-1-dev libgtk-4-media-gstreamer \
  libwayland-dev wayland-protocols meson ninja-build
```

Then, in a clone of this repository:

```sh
packaging/debian/build-deb.sh
sudo apt install ./dist/linux-desktop-engine_*.deb
```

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

## Support the project

Star the repository, share it, or open an
[issue](https://github.com/Pedroo123/linux-desktop-engine/issues) with what
worked and what did not on your distribution. Reports from GNOME users are
especially useful.

---

<sub>Keywords: Linux desktop customization, Linux ricing, animated wallpaper,
live wallpaper, COSMIC themes, COSMIC desktop, Pop!_OS 24.04, GNOME themes,
Ubuntu, Debian, custom dock, desktop pet, pixel art, Wayland, layer-shell, GTK4,
libadwaita, Rust.</sub>
