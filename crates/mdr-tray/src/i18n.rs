use mdr_bt::{AccentColor, LanguagePref, ResolvedLang, ThemeMode};
use tandem_wire::{AutoPowerOffDelay, ConnectionPriority, EqPresetId};

/// Localized strings for English (`En`) and Latin American Spanish (`Es419`).
pub struct L10n {
    lang: ResolvedLang,
}

impl L10n {
    pub fn from_pref(pref: LanguagePref) -> Self {
        Self {
            lang: pref.resolve(),
        }
    }

    pub fn from_code(code: &str) -> Self {
        Self::from_pref(LanguagePref::from_code(code))
    }

    pub fn is_es(&self) -> bool {
        matches!(self.lang, ResolvedLang::Es419)
    }

    pub fn app_title(&self) -> &'static str {
        "Open MDR Control"
    }

    pub fn tray_disconnected_title(&self) -> &'static str {
        if self.is_es() {
            "Open MDR Tray (Desconectado)"
        } else {
            "Open MDR Tray (Disconnected)"
        }
    }

    pub fn waiting_for_headphones(&self) -> &'static str {
        if self.is_es() {
            "Esperando auriculares Bluetooth compatibles..."
        } else {
            "Waiting for compatible Bluetooth headphones..."
        }
    }

    pub fn no_headset_connected(&self) -> &'static str {
        if self.is_es() {
            "No hay auriculares conectados"
        } else {
            "No headset connected"
        }
    }

    pub fn turn_on_hint(&self) -> &'static str {
        if self.is_es() {
            "Encendé tus auriculares Bluetooth; la bandeja se conectará automáticamente."
        } else {
            "Turn on your Bluetooth headphones; the tray will connect automatically."
        }
    }

    pub fn connecting_daemon(&self) -> &'static str {
        if self.is_es() {
            "Conectando al servicio de bandeja..."
        } else {
            "Connecting to tray daemon..."
        }
    }

    pub fn open_eq_settings(&self) -> &'static str {
        if self.is_es() {
            "Mostrar / ocultar ventana..."
        } else {
            "Toggle Control Window..."
        }
    }

    pub fn open_status_window(&self) -> &'static str {
        if self.is_es() {
            "Mostrar / ocultar ventana..."
        } else {
            "Toggle Control Window..."
        }
    }

    pub fn battery(&self) -> &'static str {
        if self.is_es() { "Batería" } else { "Battery" }
    }

    pub fn charging(&self) -> &'static str {
        if self.is_es() { "Cargando" } else { "Charging" }
    }

    pub fn codec(&self) -> &'static str {
        if self.is_es() { "Códec" } else { "Codec" }
    }

    pub fn firmware(&self) -> &'static str {
        if self.is_es() { "Firmware" } else { "Firmware" }
    }

    pub fn equalizer(&self) -> &'static str {
        if self.is_es() {
            "Ecualizador"
        } else {
            "Equalizer"
        }
    }

    pub fn flatten_eq(&self) -> &'static str {
        if self.is_es() {
            "Plano (0 dB)"
        } else {
            "Flatten (0 dB)"
        }
    }

    pub fn audio_and_settings(&self) -> &'static str {
        if self.is_es() {
            "Audio y configuración"
        } else {
            "Audio & Settings"
        }
    }

    pub fn dsee_label(&self) -> &'static str {
        if self.is_es() {
            "Escalado de audio DSEE"
        } else {
            "DSEE Audio Upscaling"
        }
    }

    pub fn bt_connection_mode(&self) -> &'static str {
        if self.is_es() {
            "Modo de conexión Bluetooth"
        } else {
            "Bluetooth Connection Mode"
        }
    }

    pub fn connection_mode_short(&self) -> &'static str {
        if self.is_es() {
            "Modo de conexión"
        } else {
            "Connection Mode"
        }
    }

    pub fn connection_priority(&self, p: ConnectionPriority) -> &'static str {
        if self.is_es() {
            match p {
                ConnectionPriority::SoundQuality => "Prioridad en calidad de sonido",
                ConnectionPriority::StableConnection => "Prioridad en conexión estable",
                ConnectionPriority::LowLatency => "Baja latencia",
                ConnectionPriority::Unknown(_) => "Desconocido",
            }
        } else {
            p.label()
        }
    }

    pub fn connection_priority_short(&self, code: u8) -> &'static str {
        if self.is_es() {
            match code {
                0 => "Calidad de sonido",
                1 => "Conexión estable",
                2 => "Baja latencia",
                _ => "Desconocido",
            }
        } else {
            match code {
                0 => "Sound Quality",
                1 => "Stable Connection",
                2 => "Low Latency",
                _ => "Unknown",
            }
        }
    }

    pub fn noise_control(&self) -> &'static str {
        if self.is_es() {
            "Control de ruido"
        } else {
            "Noise Control"
        }
    }

    pub fn multipoint_toggle_label(&self) -> &'static str {
        if self.is_es() {
            "Multipunto (conectar 2 dispositivos a la vez)"
        } else {
            "Multipoint (connect 2 devices simultaneously)"
        }
    }

    pub fn multipoint_devices_menu(&self) -> &'static str {
        if self.is_es() {
            "Dispositivos Multipunto"
        } else {
            "Multipoint Devices"
        }
    }

    pub fn paired_multipoint_heading(&self) -> &'static str {
        if self.is_es() {
            "Dispositivos emparejados y Multipunto"
        } else {
            "Paired & Multipoint Devices"
        }
    }

    pub fn switch_audio_to(&self, name: &str) -> String {
        if self.is_es() {
            format!("Cambiar audio a {name}")
        } else {
            format!("Switch audio to {name}")
        }
    }

    pub fn connect_peer(&self, name: &str) -> String {
        if self.is_es() {
            format!("Conectar {name}")
        } else {
            format!("Connect {name}")
        }
    }

    pub fn status_playing(&self) -> &'static str {
        if self.is_es() { "Reproduciendo" } else { "Playing" }
    }

    pub fn status_connected(&self) -> &'static str {
        if self.is_es() { "Conectado" } else { "Connected" }
    }

    pub fn status_paired(&self) -> &'static str {
        if self.is_es() { "Emparejado" } else { "Paired" }
    }

    pub fn play_here(&self) -> &'static str {
        if self.is_es() {
            "Reproducir acá"
        } else {
            "Play Here"
        }
    }

    pub fn connect(&self) -> &'static str {
        if self.is_es() { "Conectar" } else { "Connect" }
    }

    pub fn disconnect(&self) -> &'static str {
        if self.is_es() {
            "Desconectar"
        } else {
            "Disconnect"
        }
    }

    pub fn auto_power_off(&self) -> &'static str {
        if self.is_es() {
            "Apagado automático"
        } else {
            "Auto Power Off"
        }
    }

    pub fn auto_power_off_delay(&self, d: AutoPowerOffDelay) -> &'static str {
        if self.is_es() {
            match d {
                AutoPowerOffDelay::Minutes5 => "5 min",
                AutoPowerOffDelay::Minutes15 => "15 min",
                AutoPowerOffDelay::Minutes30 => "30 min",
                AutoPowerOffDelay::Minutes60 => "1 hora",
                AutoPowerOffDelay::Minutes180 => "3 horas",
                AutoPowerOffDelay::WhenRemovedFromEars => "Al quitarse los auriculares",
                AutoPowerOffDelay::Disabled => "No apagar",
                AutoPowerOffDelay::Unknown(_) => "Desconocido",
            }
        } else {
            d.label()
        }
    }

    pub fn power_off_headset(&self) -> &'static str {
        if self.is_es() {
            "Apagar auriculares"
        } else {
            "Power Off Headset"
        }
    }

    pub fn refresh(&self) -> &'static str {
        if self.is_es() { "Actualizar" } else { "Refresh" }
    }

    pub fn reconnect(&self) -> &'static str {
        if self.is_es() { "Reconectar" } else { "Reconnect" }
    }

    pub fn reconnect_now(&self) -> &'static str {
        if self.is_es() {
            "Reconectar ahora"
        } else {
            "Reconnect Now"
        }
    }

    pub fn language_menu(&self) -> &'static str {
        if self.is_es() { "Idioma" } else { "Language" }
    }

    pub fn lang_auto(&self) -> &'static str {
        if self.is_es() {
            "Automático (Sistema)"
        } else {
            "Auto (System)"
        }
    }

    pub fn lang_en(&self) -> &'static str {
        "English"
    }

    pub fn lang_es(&self) -> &'static str {
        "Español (Latinoamérica)"
    }

    pub fn theme_mode_label(&self, mode: ThemeMode) -> &'static str {
        match (self.is_es(), mode) {
            (true, ThemeMode::Dark) => "Oscuro",
            (true, ThemeMode::Light) => "Claro",
            (false, ThemeMode::Dark) => "Dark",
            (false, ThemeMode::Light) => "Light",
        }
    }

    pub fn accent_label(&self, accent: AccentColor) -> &'static str {
        match (self.is_es(), accent) {
            (true, AccentColor::Blue) => "Azul",
            (true, AccentColor::Green) => "Verde",
            (true, AccentColor::Red) => "Rojo",
            (true, AccentColor::Violet) => "Violeta",
            (true, AccentColor::Amber) => "Ámbar",
            (true, AccentColor::Mono) => "Monocromo",
            (false, AccentColor::Blue) => "Blue",
            (false, AccentColor::Green) => "Green",
            (false, AccentColor::Red) => "Red",
            (false, AccentColor::Violet) => "Violet",
            (false, AccentColor::Amber) => "Amber",
            (false, AccentColor::Mono) => "Mono",
        }
    }

    pub fn quit(&self) -> &'static str {
        if self.is_es() { "Salir" } else { "Quit" }
    }

    pub fn preset_name(&self, id: EqPresetId, fallback: &str) -> String {
        if !self.is_es() {
            return if fallback.is_empty() {
                id.default_name().to_string()
            } else {
                fallback.to_string()
            };
        }
        match id {
            EqPresetId::Off => "Desactivado".to_string(),
            EqPresetId::Rock => "Rock".to_string(),
            EqPresetId::Pop => "Pop".to_string(),
            EqPresetId::Jazz => "Jazz".to_string(),
            EqPresetId::Dance => "Dance".to_string(),
            EqPresetId::Edm => "EDM".to_string(),
            EqPresetId::RnbHipHop => "R&B / Hip-Hop".to_string(),
            EqPresetId::Acoustic => "Acústico".to_string(),
            EqPresetId::Bright => "Brillante".to_string(),
            EqPresetId::Excited => "Entusiasta".to_string(),
            EqPresetId::Mellow => "Suave".to_string(),
            EqPresetId::Relaxed => "Relajado".to_string(),
            EqPresetId::Vocal => "Vocal".to_string(),
            EqPresetId::Treble => "Realce de agudos".to_string(),
            EqPresetId::Bass => "Realce de graves".to_string(),
            EqPresetId::Speech => "Voz".to_string(),
            EqPresetId::Heavy => "Pesado".to_string(),
            EqPresetId::Clear => "Claro".to_string(),
            EqPresetId::Hard => "Duro".to_string(),
            EqPresetId::Soft => "Suave".to_string(),
            EqPresetId::Custom => "Personalizado".to_string(),
            EqPresetId::User1 => "Personalizado 1".to_string(),
            EqPresetId::User2 => "Personalizado 2".to_string(),
            EqPresetId::User3 => "Personalizado 3".to_string(),
            EqPresetId::User4 => "Personalizado 4".to_string(),
            EqPresetId::User5 => "Personalizado 5".to_string(),
            EqPresetId::Unknown(_) => fallback.to_string(),
        }
    }

    pub fn general_setting_label(&self, key: &str) -> String {
        if key == "MULTIPOINT_SETTING" {
            return self.multipoint_toggle_label().to_string();
        }
        key.split('_')
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut chs = w.chars();
                match chs.next() {
                    Some(first) => {
                        format!(
                            "{}{}",
                            first.to_ascii_uppercase(),
                            chs.as_str().to_ascii_lowercase()
                        )
                    }
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn format_battery_text(&self, raw: &str) -> String {
        if self.is_es() {
            raw.replace("(Charging)", "(Cargando)")
                .replace("Unknown", "Desconocida")
                .replace("Case", "Estuche")
        } else {
            raw.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_en_and_es_latam() {
        let en = L10n::from_pref(LanguagePref::En);
        assert_eq!(en.equalizer(), "Equalizer");
        assert_eq!(en.play_here(), "Play Here");

        let es = L10n::from_pref(LanguagePref::Es419);
        assert_eq!(es.equalizer(), "Ecualizador");
        assert_eq!(es.play_here(), "Reproducir acá");
        assert_eq!(es.theme_mode_label(ThemeMode::Light), "Claro");
        assert_eq!(es.accent_label(AccentColor::Green), "Verde");
        assert_eq!(es.preset_name(EqPresetId::Off, "Off"), "Desactivado");
    }
}
