mod cli;
mod i18n;
mod icon;
mod ipc;
mod tray;
mod window;

use clap::Parser;
use cli::{CliArgs, run_cli};

fn main() {
    let args = CliArgs::parse();

    if args.window {
        if let Err(err) = window::run_window() {
            eprintln!("Window error: {err}");
            std::process::exit(1);
        }
        return;
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");

    if let Some(cmd) = args.command {
        if let Err(err) = rt.block_on(run_cli(cmd, args.mac)) {
            eprintln!("Error: {err}");
            std::process::exit(1);
        }
        return;
    }

    if let Err(err) = rt.block_on(tray::run_tray_daemon(args.mac)) {
        eprintln!("Tray error: {err}");
        std::process::exit(1);
    }
}
