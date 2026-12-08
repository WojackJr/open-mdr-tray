use mdr_bt::DeviceView;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IpcRequest {
    GetState,
    SetEq { preset_id: u8, bands: Vec<u8> },
    SetDsee { enabled: bool },
    SetConnectionMode { priority: u8 },
    SetAutoPowerOff { delay: u8 },
    SetGeneralBool { inquired_type: u8, enabled: bool },
    SetNcAsmOnOff { enabled: bool },
    SwitchSource { mac: String },
    ControlPeer { action: u8, mac: String },
    SetLanguage { code: String },
    SetAppearance { theme_mode: String, accent_color: String },
    Refresh,
    Reconnect,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IpcResponse {
    State(DeviceView),
    Ok,
    Err(String),
}

pub fn socket_path() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        PathBuf::from(dir).join("open-mdr-tray.sock")
    } else {
        PathBuf::from("/tmp/open-mdr-tray.sock")
    }
}

pub fn window_pid_path() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        PathBuf::from(dir).join("open-mdr-tray-window.pid")
    } else {
        PathBuf::from("/tmp/open-mdr-tray-window.pid")
    }
}

pub async fn start_ipc_server<F, Fut>(handler: F) -> std::io::Result<()>
where
    F: Fn(IpcRequest) -> Fut + Send + Sync + Clone + 'static,
    Fut: std::future::Future<Output = IpcResponse> + Send,
{
    let path = socket_path();
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;

    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let h = handler.clone();
            tokio::spawn(async move {
                let (reader, mut writer) = stream.into_split();
                let mut lines = BufReader::new(reader).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let resp = match serde_json::from_str::<IpcRequest>(&line) {
                        Ok(req) => h(req).await,
                        Err(e) => IpcResponse::Err(e.to_string()),
                    };
                    if let Ok(mut json) = serde_json::to_string(&resp) {
                        json.push('\n');
                        if writer.write_all(json.as_bytes()).await.is_err() {
                            break;
                        }
                    }
                }
            });
        }
    });

    Ok(())
}

pub async fn send_ipc(req: &IpcRequest) -> Result<IpcResponse, String> {
    let path = socket_path();
    let stream = UnixStream::connect(&path)
        .await
        .map_err(|e| format!("Tray daemon not running ({e})"))?;
    let (reader, mut writer) = stream.into_split();
    let mut msg = serde_json::to_string(req).map_err(|e| e.to_string())?;
    msg.push('\n');
    writer
        .write_all(msg.as_bytes())
        .await
        .map_err(|e| e.to_string())?;

    let mut lines = BufReader::new(reader).lines();
    let line = lines
        .next_line()
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Empty IPC response".to_string())?;
    serde_json::from_str::<IpcResponse>(&line).map_err(|e| e.to_string())
}
