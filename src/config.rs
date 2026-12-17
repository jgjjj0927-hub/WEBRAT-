// src/config.rs// src/config.rs
use serde::{Deserialize, Serialize};

mod build_env {
    include!("build_env.rs");
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub c2_url: String,
    pub ws_url: String,
    pub api_key: String,
    pub bot_id: String,
    pub reconnect_sec: u64,
    pub heartbeat_sec: u64,
    pub poll_sec: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            c2_url: build_env::C2_URL.to_string(),
            ws_url: build_env::WS_URL.to_string(),
            api_key: build_env::API_KEY.to_string(),
            bot_id: "".to_string(),
            reconnect_sec: 10,
            heartbeat_sec: 30,
            poll_sec: 2,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let path = dirs::config_dir()
            .map(|p| p.join("webrat").join("config.json"))
            .unwrap_or_else(|| std::path::PathBuf::from("config.json"));
        if let Ok(data) = std::fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str(&data) {
                return cfg;
            }
        }
        let cfg = Self::default();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, serde_json::to_string_pretty(&cfg).unwrap());
        cfg
    }
}
