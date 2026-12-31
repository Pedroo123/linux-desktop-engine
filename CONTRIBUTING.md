# Contributing

Thanks for helping. This guide covers running the app locally, testing a
change, and sending a pull request.

## Set up

You need Rust **1.92 or newer** ([rustup](https://rustup.rs)) and, on
Ubuntu / Pop!_OS 24.04:

```sh
sudo apt install git libgtk-4-dev libadwaita-1-dev libgtk-4-media-gstreamer \
  libwayland-dev wayland-protocols meson ninja-build
```

`gtk4-layer-shell` is not packaged on 24.04. Build it once, then export the two
variables in **every new terminal** before using `cargo`:

```sh
scripts/build-layer-shell.sh
export PKG_CONFIG_PATH="$PWD/target/layer-shell/lib/pkgconfig"
export LD_LIBRARY_PATH="$PWD/target/layer-shell/lib"
```

On Debian 13, install `libgtk4-layer-shell-dev` and skip those three commands.

## Run locally

Running the app **restyles your real desktop** when you apply a theme.

If you also have the package installed, restore first. Only one dock session
can run at a time, so otherwise you would still be looking at the installed one:

```sh
linux-desktop-engine --restore
```

It is worth keeping your own copy of your COSMIC settings while developing:

```sh
cp -a ~/.config/cosmic ~/cosmic-backup
```

Then:

```sh
cargo run                        # theme chooser
cargo run -- --apply winter      # apply a theme without the window
cargo run -- --session           # dock and wallpaper, errors printed here
cargo run -- --restore           # put the desktop back; also stops the session
```

Run `--restore` when you finish. A theme applied from a development build adds
a login entry that points into `target/` and will not work after a reboot.

## Where things live

| Path | Contents |
|------|----------|
| `src/render/` | Pixel art: wallpaper scenes and pet sprites |
| `src/pet.rs` | How the pet behaves |
| `src/theme.rs`, `themes/` | Theme format and the built-in themes |
| `src/platform/` | Desktop-specific code (COSMIC, GNOME) |
| `src/snapshot.rs` | Saving and restoring the user's settings |
| `src/ui/` | Chooser, editor, dock and wallpaper windows |
| `gnome-extension/` | Window placement on GNOME |
| `packaging/` | `.deb`, Flatpak and app metadata |

## Test before sending a pull request

### 1. Automated tests (always)

```sh
cargo test
cargo build 2>&1 | grep warning   # should print nothing
```

Without the GTK headers you can still test everything except the windows:

```sh
cargo test --lib --no-default-features --features cosmic
```

Add a test for new logic. Use a temporary folder, never the real home
directory (see `Dirs::under` in the existing tests).

### 2. Artwork (if you touched `src/render/`)

```sh
cargo run --no-default-features --example render-art -- art
```

Look at the PNGs in `art/`, attach them to the pull request, and do not commit
the folder.

### 3. On the desktop (if you touched the UI, a theme or `src/platform/`)

On COSMIC, after backing up your settings as shown above:

- [ ] Summer, Winter and Spring each apply, with wallpaper, colors, dock and pet.
- [ ] The system dock is hidden, and windows do not cover ours.
- [ ] Dock icons open apps, then focus and minimize them.
- [ ] The CPU, RAM and disk readings are right.
- [ ] Every companion walks or floats, and **No pet** removes it.
- [ ] Switching low memory mode restarts the dock and back again.
- [ ] Each dock visibility setting behaves as described in the README, with a
      fullscreen and a maximized window.
- [ ] The pet leaves and returns, and reacts to hover and the house button.
- [ ] With a GitHub username the avatar and popup show; without one there is no
      GitHub space.
- [ ] A custom theme can be created, saved, exported and imported.
- [ ] `cargo run -- --restore` brings your desktop back, and
      `diff -r ~/.config/cosmic ~/cosmic-backup` shows nothing caused by the app.

For GNOME changes, install the `.deb` in a virtual machine (GNOME 46 or newer),
log out and in, and go through the same list.

### 4. Packaging (if you touched `packaging/`)

```sh
packaging/debian/build-deb.sh
desktop-file-validate packaging/*.desktop
appstreamcli validate --no-net packaging/*.metainfo.xml
```

## Send the pull request

1. Fork the repository and create a branch from `main`.
2. Keep one topic per pull request.
3. In the description, say what changed and why, which desktop and version you
   tested on, and which checks you skipped. Add screenshots for visual changes.

Two rules for every change:

- **Anything the app modifies must be restorable.** Record it in the snapshot
  before the first write.
- **Only add art you have the right to share.** Original work, or a license
  compatible with Apache-2.0. No characters or mascots from other products.

## Releases

Every push to `main` that changes more than documentation is tested and, if it
passes, tagged and published with its `.deb` by
`.github/workflows/release.yml`. The patch number goes up by itself; to start a
new minor or major version, raise `version` in `Cargo.toml`. Put `[skip ci]` in
the commit message to push without releasing. Do not create tags by hand.

Contributions are accepted under the project's [Apache-2.0 license](LICENSE).
