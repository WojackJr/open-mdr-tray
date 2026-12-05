use clap::{Parser, Subcommand};
use mdr_bt::{AppConfig, MdrSession, discover_compatible_devices};
use tandem_wire::{AutoPowerOffDelay, ConnectionPriority, EqPresetId, PeripheralAction};

#[derive(Debug, Parser)]
#[command(name = "open-mdr-tray", version, about = "Open Linux tray & CLI for Tandem/MDR headphones")]
pub struct CliArgs {
    /// Target Bluetooth MAC address (overrides config preferred_mac)
    #[arg(long)]
    pub mac: Option<String>,

    /// Open the EQ & device settings window (connects to running tray daemon over IPC)
    #[arg(long, hide = true)]
    pub window: bool,

    #[command(subcommand)]
    pub command: Option<CliCommand>,
}

#[derive(Debug, Subcommand)]
pub enum CliCommand {
    /// List compatible paired Bluetooth accessories
    Devices,
    /// Connect to headphones and print full capabilities & current state
    Status,
    /// Set EQ preset (e.g. off, rock, pop, jazz, vocal, bright, excited, mellow, relaxed, bass, treble, speech, custom)
    Eq {
        preset: String,
    },
    /// Enable or disable DSEE upscaling (on/off)
    Dsee {
        state: String,
    },
    /// Set Bluetooth audio connection priority (quality / stable)
    Mode {
        priority: String,
    },
    /// Set Auto Power Off delay (5m, 15m, 30m, 60m, 180m, off)
    AutoOff {
        delay: String,
    },
    /// Switch active multipoint playback source to a paired MAC address
    SwitchSource {
        mac: String,
    },
    /// Connect or disconnect a paired multipoint peer
    Peer {
        action: String,
        mac: String,
    },
}

pub async fn run_cli(cmd: CliCommand, mac_override: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = AppConfig::load();
    let mac = mac_override.or(cfg.preferred_mac);

    match cmd {
        CliCommand::Devices => {
            let devs = discover_compatible_devices().await?;
            if devs.is_empty() {
                println!("No compatible paired devices found.");
            } else {
                for d in devs {
                    println!(
                        "{}  {}  [{}]  uuid={}",
                        d.address,
                        d.name,
                        if d.connected { "connected" } else { "disconnected" },
                        d.service_uuid
                    );
                }
            }
        }
        CliCommand::Status => {
            let session = MdrSession::connect(mac.as_deref()).await?;
            // Allow any trailing asynchronous status notifications to arrive briefly.
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            let s = session.state();
            println!("Device:       {} ({})", s.display_name(), s.mac);
            println!(
                "Firmware:     {}",
                s.firmware_version.as_deref().unwrap_or("Unknown")
            );
            println!(
                "Protocol:     {:?} (T1={}, T2={})",
                s.protocol_version, s.table1_enabled, s.table2_enabled
            );
            println!("Battery:      {}", s.battery_summary());
            println!(
                "Codec:        {}",
                s.codec.map(|c| c.label()).unwrap_or("Unknown")
            );
            println!("DSEE mode:    {:?}", s.upscaling_mode.map(|(_, m)| m));
            println!("DSEE effect:  {:?}", s.upscaling_effect);
            println!("Conn mode:    {:?}", s.connection_mode.map(|(_, m)| m));
            println!(
                "AutoPowerOff: enabled={:?}, delay={:?}",
                s.auto_power_off_enabled, s.auto_power_off
            );
            if let Some(cap) = &s.eq_capability {
                println!(
                    "EQ Cap:       type={}, bands={}, steps={}, presets={}",
                    cap.inquired_type,
                    cap.band_count,
                    cap.level_steps,
                    cap.presets
                        .iter()
                        .map(|p| format!("{}({})", p.name, p.id.as_byte()))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            if !s.eq_bands_desc.is_empty() {
                println!(
                    "EQ Bands:     {}",
                    s.eq_bands_desc
                        .iter()
                        .map(|b| b.label())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            if let Some(eq) = &s.eq_params {
                println!("EQ Active:    {:?} {:?}", eq.preset, eq.bands);
            }
            if let Some(peri) = &s.peripheral {
                println!(
                    "Multipoint:   focus_slot={}, source_switch={:?}",
                    peri.playback_focus_slot, s.source_switch_control
                );
                for p in &peri.peers {
                    println!(
                        "  Peer: {}  slot={}  cod={:?}  {}",
                        p.mac, p.connected_slot, p.class_of_device, p.name
                    );
                }
            }
            for gs in &s.general_settings {
                println!(
                    "General[0x{:02x}]: {} = {:?} ({})",
                    gs.inquired_type,
                    gs.title,
                    gs.enabled,
                    gs.summary.as_deref().unwrap_or("")
                );
            }
            println!("Features T1:  {:?}", s.features_t1.iter().map(|f| f.feature).collect::<Vec<_>>());
            println!("Features T2:  {:?}", s.features_t2.iter().map(|f| f.feature).collect::<Vec<_>>());
        }
        CliCommand::Eq { preset } => {
            let session = MdrSession::connect(mac.as_deref()).await?;
            let id = parse_preset(&preset).ok_or("Unknown preset name")?;
            let current_bands = session
                .state()
                .eq_params
                .map(|p| p.bands)
                .unwrap_or_default();
            // Send empty bands when switching to a factory preset, or keep bands for custom.
            let bands_to_send = if matches!(id, EqPresetId::Custom | EqPresetId::User1 | EqPresetId::User2) {
                current_bands
            } else {
                Vec::new()
            };
            session.set_eq_preset(id, &bands_to_send).await?;
            println!("EQ updated to {:?}", id);
        }
        CliCommand::Dsee { state } => {
            let session = MdrSession::connect(mac.as_deref()).await?;
            let enabled = matches!(state.to_ascii_lowercase().as_str(), "on" | "auto" | "1" | "true");
            session.set_upscaling(enabled).await?;
            println!("DSEE set to {}", if enabled { "Auto" } else { "Off" });
        }
        CliCommand::Mode { priority } => {
            let session = MdrSession::connect(mac.as_deref()).await?;
            let p = match priority.to_ascii_lowercase().as_str() {
                "quality" | "sound" => ConnectionPriority::SoundQuality,
                "stable" | "connection" => ConnectionPriority::StableConnection,
                _ => return Err("Use 'quality' or 'stable'".into()),
            };
            session.set_connection_mode(p).await?;
            println!("Connection mode set to {}", p.label());
        }
        CliCommand::AutoOff { delay } => {
            let session = MdrSession::connect(mac.as_deref()).await?;
            let d = match delay.to_ascii_lowercase().as_str() {
                "5m" | "5" => AutoPowerOffDelay::Minutes5,
                "15m" | "15" => AutoPowerOffDelay::Minutes15,
                "30m" | "30" => AutoPowerOffDelay::Minutes30,
                "60m" | "60" | "1h" => AutoPowerOffDelay::Minutes60,
                "180m" | "180" | "3h" => AutoPowerOffDelay::Minutes180,
                "off" | "disable" | "disabled" => AutoPowerOffDelay::Disabled,
                _ => return Err("Use 5m, 15m, 30m, 60m, 180m, or off".into()),
            };
            session.set_auto_power_off(d).await?;
            println!("Auto Power Off set to {}", d.label());
        }
        CliCommand::SwitchSource { mac: peer_mac } => {
            let session = MdrSession::connect(mac.as_deref()).await?;
            session.switch_multipoint_source(&peer_mac).await?;
            println!("Switched playback focus to {peer_mac}");
        }
        CliCommand::Peer { action, mac: peer_mac } => {
            let session = MdrSession::connect(mac.as_deref()).await?;
            let act = match action.to_ascii_lowercase().as_str() {
                "connect" => PeripheralAction::Connect,
                "disconnect" => PeripheralAction::Disconnect,
                "unpair" => PeripheralAction::Unpair,
                _ => return Err("Action must be connect, disconnect, or unpair".into()),
            };
            session.control_peer(act, &peer_mac).await?;
            println!("Peer {peer_mac}: {action}");
        }
    }

    Ok(())
}

fn parse_preset(s: &str) -> Option<EqPresetId> {
    Some(match s.to_ascii_lowercase().as_str() {
        "off" => EqPresetId::Off,
        "rock" => EqPresetId::Rock,
        "pop" => EqPresetId::Pop,
        "jazz" => EqPresetId::Jazz,
        "dance" => EqPresetId::Dance,
        "edm" => EqPresetId::Edm,
        "rnb" | "hiphop" => EqPresetId::RnbHipHop,
        "acoustic" => EqPresetId::Acoustic,
        "bright" => EqPresetId::Bright,
        "excited" => EqPresetId::Excited,
        "mellow" => EqPresetId::Mellow,
        "relaxed" => EqPresetId::Relaxed,
        "vocal" => EqPresetId::Vocal,
        "treble" => EqPresetId::Treble,
        "bass" => EqPresetId::Bass,
        "speech" => EqPresetId::Speech,
        "heavy" => EqPresetId::Heavy,
        "clear" => EqPresetId::Clear,
        "hard" => EqPresetId::Hard,
        "soft" => EqPresetId::Soft,
        "custom" => EqPresetId::Custom,
        "custom1" | "user1" => EqPresetId::User1,
        "custom2" | "user2" => EqPresetId::User2,
        _ => return None,
    })
}
