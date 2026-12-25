# Distribution candidates

The scripts run on Ubuntu 26.04 amd64, with the Rust toolchain pinned in
`rust-toolchain`. Package-managed builds disable upstream self-updates.
The store build additionally disables runtime desktop integration installers.

## Native package

Run `./packaging/strada/build.sh deb`. The script uses dpkg-shlibdeps to derive
library requirements, includes the launcher, icons, AppStream metadata and
licenses, and writes the Debian package to `target/dist`. Run
`apt-get -s install ./target/dist/strada_1.0.0_amd64.deb` to check dependencies.

## Experimental store packaging

Run `./packaging/strada/build.sh store` before building either format.
The scripts produce local candidates only. Keep them out of public releases
until previews, filesystem permissions, media codecs, and app upgrades pass
under each store's confinement.

* Flatpak requires the GNOME 51 SDK and Platform, curl and tar. Run
  `./packaging/strada/flatpak-prepare.sh target/gnome51` once in a clean build
  directory, then `./packaging/strada/flatpak.sh target/gnome51`. It builds
  Poppler from the pinned source and packages a prebuilt amd64 executable.
  This is a local bundle recipe. A Flathub submission additionally needs an
  offline source build, a reviewed manifest and verified publishing identity.
* Snap requires snapd and squashfs-tools. Run `./packaging/strada/snap.sh`.
  The test snap uses core26 and the gnome-core26 content provider.
  Strict confinement still needs an installed test on a disposable system.
  Verify that a preview renderer can start within confinement. Never disable
  preview isolation to make it start.

The GitHub workflow runs checks only. It does not sign, publish or upload builds.
