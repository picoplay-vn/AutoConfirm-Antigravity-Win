use crate::config::AppConfig;
use chrono::Local;
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use uiautomation::controls::ControlType;
use uiautomation::UIAutomation;

const MAX_LOGS: usize = 50;

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub time: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppState {
    pub running: bool,
    pub window_detected: bool,
    pub confirm_count: u64,
    pub last_confirmed: Option<String>,
    pub logs: VecDeque<LogEntry>,
    pub config: AppConfig,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        let mut logs = VecDeque::with_capacity(MAX_LOGS);
        logs.push_front(LogEntry {
            time: now_time(),
            message: "Đã khởi động và bắt đầu theo dõi Antigravity".to_string(),
        });
        Self {
            running: true,
            window_detected: false,
            confirm_count: 0,
            last_confirmed: None,
            logs,
            config,
        }
    }

    pub fn push_log(&mut self, msg: impl Into<String>) {
        if self.logs.len() >= MAX_LOGS {
            self.logs.pop_back();
        }
        self.logs.push_front(LogEntry {
            time: now_time(),
            message: msg.into(),
        });
    }
}

pub fn now_time() -> String {
    Local::now().format("%H:%M:%S").to_string()
}

pub fn spawn_watcher<F>(state: Arc<Mutex<AppState>>, notify: F)
where
    F: Fn() + Send + 'static,
{
    thread::spawn(move || {
        let automation = match UIAutomation::new() {
            Ok(a) => a,
            Err(err) => {
                if let Ok(mut s) = state.lock() {
                    s.push_log(format!("Không thể khởi tạo Windows UI Automation: {}", err));
                }
                notify();
                return;
            }
        };

        let root = match automation.get_root_element() {
            Ok(r) => r,
            Err(err) => {
                if let Ok(mut s) = state.lock() {
                    s.push_log(format!("Không thể truy cập desktop root: {}", err));
                }
                notify();
                return;
            }
        };

        loop {
            let (running, window_keyword, button_keywords, poll_ms, delay_before_ms, cooldown_ms) = {
                let s = state.lock().unwrap();
                let keywords: Vec<String> = s
                    .config
                    .button_keyword
                    .split(',')
                    .map(|k| k.trim().to_string())
                    .filter(|k| !k.is_empty())
                    .collect();
                (
                    s.running,
                    s.config.window_keyword.clone(),
                    keywords,
                    s.config.poll_ms.max(150),
                    s.config.delay_before_enter_ms,
                    s.config.cooldown_ms.max(300),
                )
            };

            if !running {
                thread::sleep(Duration::from_millis(250));
                continue;
            }

            let window_matcher = automation
                .create_matcher()
                .from(root.clone())
                .depth(1)
                .timeout(0)
                .control_type(ControlType::Window)
                .contains_name(&window_keyword);

            match window_matcher.find_first() {
                Ok(window) => {
                    let mut changed = false;
                    {
                        let mut s = state.lock().unwrap();
                        if !s.window_detected {
                            s.window_detected = true;
                            changed = true;
                        }
                    }

                    let mut matched_button = None;
                    for kw in &button_keywords {
                        let button_matcher = automation
                            .create_matcher()
                            .from(window.clone())
                            .timeout(0)
                            .control_type(ControlType::Button)
                            .contains_name(kw);

                        if let Ok(button) = button_matcher.find_first() {
                            let is_enabled = button.is_enabled().unwrap_or(false);
                            let is_offscreen = button.is_offscreen().unwrap_or(false);
                            if is_enabled && !is_offscreen {
                                matched_button = Some((button, kw.clone()));
                                break;
                            }
                        }
                    }

                    if let Some((button, fallback_kw)) = matched_button {
                        if delay_before_ms > 0 {
                            thread::sleep(Duration::from_millis(delay_before_ms));
                            if !state.lock().unwrap().running {
                                continue;
                            }
                        }

                        let btn_name = button.get_name().unwrap_or(fallback_kw);
                        let _ = button.set_focus();
                        match button.send_keys("{enter}", 10) {
                            Ok(_) => {
                                let now = now_time();
                                let mut s = state.lock().unwrap();
                                s.confirm_count += 1;
                                s.last_confirmed = Some(now);
                                s.push_log(format!(
                                    "Đã nhấn Enter xác nhận nút \"{}\" (chờ {}ms)",
                                    btn_name, cooldown_ms
                                ));
                                drop(s);
                                notify();
                                thread::sleep(Duration::from_millis(cooldown_ms));
                                continue;
                            }
                            Err(err) => {
                                let mut s = state.lock().unwrap();
                                s.push_log(format!("Lỗi gửi phím Enter: {}", err));
                                changed = true;
                            }
                        }
                    }

                    if changed {
                        notify();
                    }
                }
                Err(_) => {
                    let mut changed = false;
                    {
                        let mut s = state.lock().unwrap();
                        if s.window_detected {
                            s.window_detected = false;
                            changed = true;
                        }
                    }
                    if changed {
                        notify();
                    }
                }
            }

            thread::sleep(Duration::from_millis(poll_ms));
        }
    });
}
