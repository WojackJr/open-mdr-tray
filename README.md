# Open MDR Tray

**Language / Idioma:** **English** · [Español (Latinoamérica)](README.es-419.md)

A lightweight, clean-room Linux **System Tray**, **CLI**, and **Equalizer/Settings** utility written in Rust for Bluetooth headphones compatible with the MDR / Tandem RFCOMM control protocol (tested live on **WH-CH520**, with dynamic capability negotiation for multi-model support).

## Screenshots

| Dark + Blue (`en`) | Light + Green (`es-419`) |
| :---: | :---: |
| ![Open MDR Tray - Dark Blue EN](docs/screenshots/window-en.png) | ![Open MDR Tray - Light Green ES-LA](docs/screenshots/window-es-419.png) |

## Features
- **Zero telemetry, zero cloud accounts, zero ads, zero intrusive notifications.**
- **Dynamic Multi-Model Support:** Queries each connected headset's supported features at handshake and exposes only supported controls.
- **Native KDE/Freedesktop System Tray (`ksni`):**
  - Custom anti-aliased ARGB32 headphone + battery bar icon, plus a scalable SVG / 256×256 PNG application icon (`open-mdr-tray`).
  - Single-instance tray toggle: 1st left-click opens the control window, 2nd click closes it cleanly without spawning duplicate windows.
  - Battery percentage, charging state, and active audio codec (`SBC`, `AAC`, `LDAC`, `aptX`, `LC3`).
  - Quick EQ preset switching, DSEE toggle, Bluetooth connection mode (`Sound Quality` vs `Stable Connection`), Multipoint toggle & paired device source switching, Noise Control toggle (on ANC models), Auto Power Off (when supported), Language selector (`Auto` / `English` / `Español (Latinoamérica)`), and Power Off.
- **Polished On-Demand Equalizer & Settings Window (`egui` / `eframe`):**
  - Supports **Dark / Light theme modes** plus **6 accent color palettes** (**Blue**, **Green**, **Red**, **Violet**, **Amber**, **Mono**) switched live from the window header and saved in `~/.config/open-mdr-tray/config.toml`.
  - Features a custom vector headphone badge, pill-style segmented switches, Multipoint device cards, and vertical multi-band EQ rack sliders (`Clear Bass` + `400 Hz`..`16 kHz`) without keeping GPU memory allocated while minimized to the tray.
- **Bilingual Support (English & Español Latinoamérica):**
  - Automatically follows your system locale (`es-*` → Latin American Spanish `es-419`, otherwise English `en`) or can be switched live from the window header or tray *Language / Idioma* submenu and saved in `~/.config/open-mdr-tray/config.toml`.
- **CLI Mode:** Inspect devices, check status, or script EQ/DSEE/Multipoint changes from the terminal.

## Workspace Layout
- `crates/tandem-wire` — Pure binary framing, escaping, checksum, alternating-bit ACK, and Table 1 / Table 2 message codecs.
- `crates/mdr-bt` — BlueZ D-Bus + RFCOMM async transport (`bluer` + `tokio`), session manager, and local config (`~/.config/open-mdr-tray/config.toml`).
- `crates/mdr-tray` — System tray daemon (`ksni`), local Unix socket IPC (`$XDG_RUNTIME_DIR/open-mdr-tray.sock`), on-demand `egui` window, and CLI.

## Requirements (Linux)
- `bluez` (`bluetooth.service` active) and paired headphones
- `dbus` (`libdbus-1`)
- Desktop tray host supporting `StatusNotifierItem` (native in KDE Plasma; `appindicator` extension on GNOME)

## Build & Install
```bash
cargo test --workspace
cargo build --release
install -Dm755 target/release/open-mdr-tray ~/.local/bin/open-mdr-tray
install -Dm644 packaging/open-mdr-tray.desktop ~/.local/share/applications/open-mdr-tray.desktop
install -Dm644 packaging/open-mdr-tray.svg ~/.local/share/icons/hicolor/scalable/apps/open-mdr-tray.svg
install -Dm644 packaging/open-mdr-tray.png ~/.local/share/icons/hicolor/256x256/apps/open-mdr-tray.png
```

### Portable Archive & AppImage (`dist/`)
- `dist/open-mdr-tray-0.1.0-linux-x86_64.tar.gz` — Portable bundle with `./install.sh` (binary, `.desktop`, SVG/PNG icons, and `systemd --user` service).
- `dist/Open_MDR_Tray-0.1.0-x86_64.AppImage` — Self-contained AppImage. If your system does not have `libfuse2` installed, run with:
  ```bash
  APPIMAGE_EXTRACT_AND_RUN=1 ./Open_MDR_Tray-0.1.0-x86_64.AppImage
  ```

### Optional Autostart (systemd user service)
```bash
install -Dm644 packaging/open-mdr-tray.service ~/.config/systemd/user/open-mdr-tray.service
systemctl --user daemon-reload
systemctl --user enable --now open-mdr-tray.service
```

## CLI Usage
```bash
open-mdr-tray                  # Run system tray daemon
open-mdr-tray devices          # List paired compatible devices
open-mdr-tray status           # Print device info, battery, codec, EQ, and multipoint peers
open-mdr-tray eq vocal         # Switch EQ preset
open-mdr-tray dsee on          # Toggle DSEE
open-mdr-tray mode quality     # Switch Bluetooth connection priority (quality / stable)
open-mdr-tray switch-source 02:00:00:44:55:66
```

## License
MIT
