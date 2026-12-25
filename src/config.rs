use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const RUN_REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE_NAME: &str = "AntigravityAutoConfirm";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme: String,
    pub window_keyword: String,
    pub button_keyword: String,
    pub poll_ms: u64,
    #[serde(default)]
    pub delay_before_enter_ms: u64,
    pub cooldown_ms: u64,
    pub close_to_tray: bool,
    pub start_minimized: bool,
    pub auto_start: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            window_keyword: "Antigravity".to_string(),
            button_keyword: "Submit, Confirm".to_string(),
            poll_ms: 500,
            delay_before_enter_ms: 0,
            cooldown_ms: 1500,
            close_to_tray: true,
            start_minimized: false,
            auto_start: false,
        }
    }
}

fn config_path() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    base.join("AntigravityAutoConfirm").join("config.json")
}

impl AppConfig {
    pub fn load() -> Self {
        let path = config_path();
        if let Ok(content) = fs::read_to_string(path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&content) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
        sync_auto_start(self.auto_start);
    }
}

pub fn sync_auto_start(enabled: bool) {
    if enabled {
        if let Ok(exe) = std::env::current_exe() {
            let value = format!("\"{}\" --minimized", exe.display());
            let _ = Command::new("reg")
                .args([
                    "add",
                    RUN_REG_KEY,
                    "/v",
                    RUN_VALUE_NAME,
                    "/t",
                    "REG_SZ",
                    "/d",
                    &value,
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
    } else {
        let _ = Command::new("reg")
            .args(["delete", RUN_REG_KEY, "/v", RUN_VALUE_NAME, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
}
