# Open MDR Tray

**Idioma / Language:** [English](README.md) · **Español (Latinoamérica)**

Una utilidad ligera e independiente (*clean-room*) para Linux escrita en Rust que ofrece **bandeja del sistema**, **CLI** y **ecualizador/ajustes** para audífonos Bluetooth compatibles con el protocolo de control MDR / Tandem por RFCOMM (probado en vivo en **WH-CH520**, con negociación dinámica de funciones para compatibilidad multimodelo).

## Capturas de pantalla

| Oscuro + Azul (`en`) | Claro + Verde (`es-419`) |
| :---: | :---: |
| ![Open MDR Tray - Oscuro Azul EN](docs/screenshots/window-en.png) | ![Open MDR Tray - Claro Verde ES-LA](docs/screenshots/window-es-419.png) |

## Características
- **Sin telemetría, sin cuentas en la nube, sin anuncios ni notificaciones molestas.**
- **Soporte multimodelo dinámico:** consulta las capacidades soportadas de cada audífono al conectarse y muestra únicamente los controles disponibles para ese modelo.
- **Bandeja del sistema nativa para KDE / Freedesktop (`ksni`):**
  - Ícono vectorial propio con barra de batería en la bandeja, además de ícono de aplicación escalable SVG y PNG 256×256 (`open-mdr-tray`).
  - Apertura/cierre en instancia única desde la bandeja: 1.er clic izquierdo abre la ventana y 2.do clic la cierra sin abrir ventanas duplicadas.
  - Porcentaje de batería, estado de carga y códec de audio activo (`SBC`, `AAC`, `LDAC`, `aptX`, `LC3`).
  - Cambio rápido de preajustes de ecualizador, DSEE, modo de conexión Bluetooth (*Calidad de sonido* vs *Conexión estable*), interruptor Multipoint y cambio de dispositivo de origen, Control de ruido (en modelos con ANC), Apagado automático (cuando aplica), selector de idioma (`Automático` / `English` / `Español (Latinoamérica)`) y apagado de los audífonos.
- **Ventana de ecualizador y ajustes bajo demanda (`egui` / `eframe`):**
  - Incluye **Modo Oscuro / Claro** y **6 variaciones de color de acento** (**Azul**, **Verde**, **Rojo**, **Violeta**, **Ámbar**, **Monocromo**) seleccionables en vivo desde el encabezado y guardadas en `~/.config/open-mdr-tray/config.toml`.
  - Consola de audio con tarjetas de dispositivos Multipoint, interruptores tipo *pill* y un rack vertical de ecualizador multibanda (`Clear Bass` + `400 Hz`..`16 kHz`) con botón **Plano (0 dB)**, sin consumir memoria GPU mientras permanece minimizada en la bandeja.
- **Soporte bilingüe (Español Latinoamérica e Inglés):**
  - Detecta automáticamente el idioma del sistema (`es-*` → `es-419`, en otro caso inglés `en`) o se cambia en tiempo real desde la ventana o el submenú *Idioma / Language* de la bandeja y se guarda en `~/.config/open-mdr-tray/config.toml`.
- **Modo CLI:** inspecciona dispositivos, consulta el estado o automatiza cambios de ecualizador, DSEE y Multipoint desde la terminal.

## Estructura del proyecto
- `crates/tandem-wire` — Entramado binario puro, secuencias de escape, checksum, ACK de bit alternante y códecs de mensajes Tabla 1 / Tabla 2.
- `crates/mdr-bt` — Transporte asíncrono BlueZ D-Bus + RFCOMM (`bluer` + `tokio`), máquina de estado de sesión y configuración local (`~/.config/open-mdr-tray/config.toml`).
- `crates/mdr-tray` — Demonio de bandeja del sistema (`ksni`), IPC por socket Unix local (`$XDG_RUNTIME_DIR/open-mdr-tray.sock`), ventana `egui` bajo demanda e interfaz CLI.

## Requisitos (Linux)
- `bluez` (`bluetooth.service` activo) y audífonos vinculados
- `dbus` (`libdbus-1`)
- Entorno con soporte de bandeja `StatusNotifierItem` (nativo en KDE Plasma; extensión `appindicator` en GNOME)

## Compilar e instalar desde el código fuente
```bash
cargo test --workspace
cargo build --release
install -Dm755 target/release/open-mdr-tray ~/.local/bin/open-mdr-tray
install -Dm644 packaging/open-mdr-tray.desktop ~/.local/share/applications/open-mdr-tray.desktop
install -Dm644 packaging/open-mdr-tray.svg ~/.local/share/icons/hicolor/scalable/apps/open-mdr-tray.svg
install -Dm644 packaging/open-mdr-tray.png ~/.local/share/icons/hicolor/256x256/apps/open-mdr-tray.png
```

### Paquete portable y AppImage (`dist/` o GitHub Releases)
- `open-mdr-tray-0.1.0-linux-x86_64.tar.gz` — Paquete portable con `./install.sh` (binario, `.desktop`, íconos SVG/PNG y servicio `systemd --user`).
- `Open_MDR_Tray-0.1.0-x86_64.AppImage` — AppImage autocontenido. Si tu distribución no incluye `libfuse2`, ejecutalo con:
  ```bash
  APPIMAGE_EXTRACT_AND_RUN=1 ./Open_MDR_Tray-0.1.0-x86_64.AppImage
  ```

### Inicio automático opcional (servicio de usuario `systemd`)
```bash
install -Dm644 packaging/open-mdr-tray.service ~/.config/systemd/user/open-mdr-tray.service
systemctl --user daemon-reload
systemctl --user enable --now open-mdr-tray.service
```

## Uso por CLI
```bash
open-mdr-tray                  # Inicia el demonio en la bandeja del sistema
open-mdr-tray devices          # Lista los dispositivos compatibles vinculados
open-mdr-tray status           # Muestra modelo, batería, códec, EQ y dispositivos Multipoint
open-mdr-tray eq vocal         # Cambia el preajuste de ecualizador
open-mdr-tray dsee on          # Activa o desactiva DSEE
open-mdr-tray mode quality     # Cambia la prioridad Bluetooth (quality / stable)
open-mdr-tray switch-source 02:00:00:44:55:66
```

## Licencia
MIT
