# Pyxsis on Plasma Wayland

The x86-64 OrionOS Arch Workstation installer bundles Pyxsis and opens its
capture picker when you press Print Screen. For a standalone build, use the
Arch packages below, then run the binaries from a logged-in Plasma Wayland
session. Keep the Rust and npm lockfiles intact.

```bash
sudo pacman -S --needed base-devel rustup nodejs npm webkit2gtk-4.1 libayatana-appindicator librsvg xdg-desktop-portal-kde wl-clipboard xdg-utils
rustup toolchain install stable
npm ci
npm run build
cargo build --release --workspace --locked --features tauri/custom-protocol
sudo install -Dm755 target/release/pyxsis /usr/local/bin/pyxsis
sudo install -Dm755 target/release/pyxsis-cli /usr/local/bin/pyxsis-cli
sudo install -Dm644 src-tauri/linux/com.orionaisystems.pyxsis.desktop /usr/local/share/applications/com.orionaisystems.pyxsis.desktop
sudo install -Dm644 src-tauri/icons/icon.png /usr/local/share/icons/hicolor/512x512/apps/com.orionaisystems.pyxsis.png
pyxsis
pyxsis-cli capture --select --output screenshot.png
```

Pyxsis asks the XDG Screenshot portal to show its picker. Plasma decides what
the picker offers. Approving capture saves a local PNG and records it in
Pyxsis history. Plasma can also keep its original PNG in Pictures. Cancelling
returns `{"cancelled":true}` and writes no Pyxsis capture.
The desktop entry gives portal requests their application name. The desktop
session must be able to resolve its executable from PATH.
The portal returns an image and no desktop geometry. Results report
`image_pixels` and omit the source region. The CLI also supports `info`,
`configure`, and `annotate`. Image clipboard copy uses `wl-copy`.

Bind the absolute path to `pyxsis --screenshot` in Plasma's Shortcuts settings
to open the picker from another app. Use Plasma Autostart with
`pyxsis --background` for an optional tray launch.

Recording, unattended monitor/window/region capture, the native Windows
selector, and signed Linux updates require their own implementation and
acceptance. This build produces executables for local validation.

To qualify a Plasma session, take one screenshot through the app and another
through the CLI, cancel once, verify PNG dimensions and clipboard paste, annotate
the saved image, then trigger the same picker through a Plasma shortcut. Use
synthetic desktop content for this check.

## Verification on December 1, 2026

Linux build, workspace tests, and Clippy passed under Ubuntu 24.04 in WSL.
A disposable Arch Workstation VM overlay verified GUI and CLI screenshot
capture, the named Plasma permission prompt, CLI cancellation, exact
clipboard PNG bytes, and annotation export at the original dimensions.
The `--screenshot` command reached the running app.
A service wrapper that terminates background children on command exit also
terminates `wl-copy`'s clipboard owner. Use a normal desktop terminal or keep
the unit active while the helper owns the clipboard.
