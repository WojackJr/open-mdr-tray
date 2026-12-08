use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// User-selected interface language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LanguagePref {
    #[default]
    Auto,
    En,
    Es419,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedLang {
    En,
    Es419,
}

/// Window surface theme mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "light" | "claro" => Self::Light,
            _ => Self::Dark,
        }
    }

    pub fn as_code(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

/// Window UI accent color palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccentColor {
    #[default]
    Blue,
    Green,
    Red,
    Violet,
    Amber,
    Mono,
}

impl AccentColor {
    pub const ALL: [Self; 6] = [
        Self::Blue,
        Self::Green,
        Self::Red,
        Self::Violet,
        Self::Amber,
        Self::Mono,
    ];

    pub fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "green" | "verde" => Self::Green,
            "red" | "rojo" => Self::Red,
            "violet" | "purple" | "violeta" => Self::Violet,
            "amber" | "orange" | "ambar" | "ámbar" => Self::Amber,
            "mono" | "gray" | "grey" | "monocromo" => Self::Mono,
            _ => Self::Blue,
        }
    }

    pub fn as_code(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Green => "green",
            Self::Red => "red",
            Self::Violet => "violet",
            Self::Amber => "amber",
            Self::Mono => "mono",
        }
    }
}

impl LanguagePref {
    pub fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Self::En,
            "es" | "es-419" | "es-ar" | "es-mx" | "es-la" => Self::Es419,
            _ => Self::Auto,
        }
    }

    pub fn as_code(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::En => "en",
            Self::Es419 => "es-419",
        }
    }

    pub fn resolve(self) -> ResolvedLang {
        match self {
            Self::En => ResolvedLang::En,
            Self::Es419 => ResolvedLang::Es419,
            Self::Auto => {
                for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
                    if let Ok(val) = std::env::var(var)
                        && !val.is_empty()
                    {
                        if val.to_ascii_lowercase().starts_with("es") {
                            return ResolvedLang::Es419;
                        }
                        return ResolvedLang::En;
                    }
                }
                ResolvedLang::En
            }
        }
    }
}

/// Minimal local user preferences (stored strictly locally, zero telemetry).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Preferred Bluetooth MAC address (e.g. "02:00:00:11:22:33") if multiple devices are paired.
    pub preferred_mac: Option<String>,
    /// Automatically poll/reconnect when a compatible headset connects in BlueZ.
    #[serde(default = "default_true")]
    pub auto_reconnect: bool,
    /// Polling interval in seconds when waiting for a paired headset to connect.
    #[serde(default = "default_poll_secs")]
    pub reconnect_interval_secs: u64,
    /// UI and tray language preference ("auto", "en", "es-419").
    #[serde(default)]
    pub language: LanguagePref,
    /// GUI theme mode ("dark" or "light").
    #[serde(default)]
    pub theme_mode: ThemeMode,
    /// GUI accent color ("blue", "green", "red", "violet", "amber", "mono").
    #[serde(default)]
    pub accent_color: AccentColor,
}

fn default_true() -> bool {
    true
}

fn default_poll_secs() -> u64 {
    5
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            preferred_mac: None,
            auto_reconnect: true,
            reconnect_interval_secs: 5,
            language: LanguagePref::Auto,
            theme_mode: ThemeMode::Dark,
            accent_color: AccentColor::Blue,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("open-mdr-tray").join("config.toml")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        let Ok(raw) = fs::read_to_string(&path) else {
            return Self::default();
        };
        toml::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let body = toml::to_string_pretty(self).unwrap_or_default();
        fs::write(path, body)
    }
}
