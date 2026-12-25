<img src="data/brand/strada.png" width="108" alt="Strada">

# Strada

Strada is a GTK 4 file manager for Linux. It is an independent fork of
[Strata 1.2.2](https://github.com/LGSE/strata/tree/ed544cf3bbb3968299ed8223148a65823739d48f).
Inspired by macOS Finder, Strada features Miller columns for navigating folders.
Press **Space** to open a floating preview, play video and audio, and zoom or pan
images while keeping the file browser available for keyboard/mouse-trackpad navigation.

## Browsing

* Press **Space** on a file to open a floating preview. Keep browsing with the arrow keys.
  Press Space again to close the preview. Single-click previews are off by default.
* Play and pause audio and video in the preview. Previews start at 80% of the browser
  window size. Use the wheel or pinch to zoom an image or video, drag to pan, and
  double-click or double-tap to fit.
* Open multiple folders in tabs and switch between them.
* Use **+** alongside Search to create a folder. Backspace moves an eligible selection
  to Trash, including in the first column. Text fields keep normal editing behavior.
* Adjust sidebar icon size and thumbnail size in Icons view. Strada can remember
  thumbnail size and sorting for each folder.
* Select a theme, follow the system light or dark mode, and create custom themes.
* Monitor transfers in the progress view. Restored tabs load the active folder first.

## Ubuntu 26.04 on amd64

Download the Debian package and run this from its directory.

```sh
sudo apt install ./strada_1.0.1_amd64.deb
```

Launch **Strada** from the applications menu or run `strada`. Its desktop ID is
`io.github.shreeshim.Strada`. The package leaves Strata, its existing dock pin and
the system default file manager in place. Strada has separate settings under
`~/.config/strada`. To reuse a theme or custom settings, close both programs,
back up both folders and copy only the chosen settings into the Strada profile.
Desktop integrations are opt-in. This standalone package does not set up an
update service. Install future Debian packages manually.

The animated WebP playback test needs the FFmpeg 9 animation decoder.
Ubuntu 26.04 with FFmpeg 8 can show a still frame instead. Media support
also depends on the installed codecs.

## Build and test

Use Rust 1.99.1 with rustfmt and Clippy. On Ubuntu, install the development packages
for GTK 4, GtkSourceView 5, Poppler GLib, GStreamer and the base GStreamer plugins,
plus build-essential, pkg-config, libfontconfig-dev, libglib2.0-dev-bin and dpkg-dev.

```sh
./packaging/strada/build.sh deb
./scripts/quality.sh
./scripts/qa.sh
```

The Debian output is in `target/dist`. The full test suites use Docker or Podman
with the upstream pinned toolkit image. See [testing](docs/testing.md) and the
[distribution notes](packaging/strada/README.md). Internal Rust crates, resource
keys and build variables retain their upstream names. Older documentation describes
the upstream project. Use this page for Strada installation instructions.

## Credits

The original work is copyright LGSE Ltd. See the [MIT license](LICENSE),
[third-party notices](THIRD_PARTY_LICENSES.md) and [bundled licenses](data/licenses).
This fork is maintained independently. Use this repository for Strada issues.
