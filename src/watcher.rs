use crate::config::AppConfig;
use crate::updater::{UpdateInfo, CURRENT_VERSION};
use chrono::Local;
use serde::Serialize;
use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use sysinfo::{ProcessRefreshKind, RefreshKind, System};
use uiautomation::controls::ControlType;
use uiautomation::patterns::UIInvokePattern;
use uiautomation::types::{TreeScope, UIProperty};
use uiautomation::variants::Variant;
use uiautomation::{UIAutomation, UIElement};

const MAX_LOGS: usize = 50;

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub time: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppState {
    pub version: String,
    pub running: bool,
    pub window_detected: bool,
    pub confirm_count: u64,
    pub last_confirmed: Option<String>,
    pub update_available: Option<UpdateInfo>,
    pub updating: bool,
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
            version: CURRENT_VERSION.to_string(),
            running: true,
            window_detected: false,
            confirm_count: 0,
            last_confirmed: None,
            update_available: None,
            updating: false,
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

fn find_matching_pids(sys: &mut System, keyword_lower: &str, self_pid: u32) -> HashSet<u32> {
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::new(),
    );

    sys.processes()
        .iter()
        .filter_map(|(pid, proc_info)| {
            let pid_u32 = pid.as_u32();
            if pid_u32 == self_pid {
                return None;
            }
            let name = proc_info.name().to_string_lossy().to_lowercase();
            let stem = name.strip_suffix(".exe").unwrap_or(&name);
            if stem == keyword_lower
                || (!keyword_lower.is_empty()
                    && name.contains(keyword_lower)
                    && !name.contains("auto-confirm"))
            {
                Some(pid_u32)
            } else {
                None
            }
        })
        .collect()
}

fn extract_button_label(button: &UIElement, true_cond: &uiautomation::core::UICondition) -> String {
    let direct = button.get_name().unwrap_or_default();
    if !direct.trim().is_empty() {
        return direct.trim().to_string();
    }
    if let Ok(children) = button.find_all(TreeScope::Descendants, true_cond) {
        for child in children {
            let name = child.get_name().unwrap_or_default();
            if !name.trim().is_empty() {
                return name.trim().to_string();
            }
        }
    }
    String::new()
}

fn has_visible_bounds(el: &UIElement) -> bool {
    if let Ok(rect) = el.get_bounding_rectangle() {
        rect.get_width() > 0 && rect.get_height() > 0
    } else {
        !el.is_offscreen().unwrap_or(true)
    }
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

        let window_cond = match automation.create_property_condition(
            UIProperty::ControlType,
            Variant::from(ControlType::Window as i32),
            None,
        ) {
            Ok(c) => c,
            Err(err) => {
                if let Ok(mut s) = state.lock() {
                    s.push_log(format!("Lỗi tạo UIA window condition: {}", err));
                }
                notify();
                return;
            }
        };

        let button_cond = match automation.create_property_condition(
            UIProperty::ControlType,
            Variant::from(ControlType::Button as i32),
            None,
        ) {
            Ok(c) => c,
            Err(err) => {
                if let Ok(mut s) = state.lock() {
                    s.push_log(format!("Lỗi tạo UIA button condition: {}", err));
                }
                notify();
                return;
            }
        };

        let true_cond = match automation.create_true_condition() {
            Ok(c) => c,
            Err(err) => {
                if let Ok(mut s) = state.lock() {
                    s.push_log(format!("Lỗi tạo UIA true condition: {}", err));
                }
                notify();
                return;
            }
        };

        let self_pid = std::process::id();
        let mut sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::new()),
        );

        loop {
            let (running, window_keyword, button_keywords, poll_ms, delay_before_ms, cooldown_ms) = {
                let s = state.lock().unwrap();
                let keywords: Vec<String> = s
                    .config
                    .button_keyword
                    .split(',')
                    .map(|k| k.trim().to_lowercase())
                    .filter(|k| !k.is_empty())
                    .collect();
                (
                    s.running,
                    s.config.window_keyword.trim().to_lowercase(),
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

            let matching_pids = find_matching_pids(&mut sys, &window_keyword, self_pid);

            let top_windows = root
                .find_all(TreeScope::Children, &window_cond)
                .unwrap_or_default();

            let target_windows: Vec<UIElement> = top_windows
                .into_iter()
                .filter(|w| {
                    let pid = w.get_process_id().unwrap_or(0) as u32;
                    if pid == self_pid {
                        return false;
                    }
                    if matching_pids.contains(&pid) {
                        return true;
                    }
                    let title = w.get_name().unwrap_or_default().to_lowercase();
                    !window_keyword.is_empty() && title.contains(&window_keyword)
                })
                .collect();

            if target_windows.is_empty() {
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
                thread::sleep(Duration::from_millis(poll_ms));
                continue;
            }

            let mut changed = false;
            let mut just_detected = false;
            {
                let mut s = state.lock().unwrap();
                if !s.window_detected {
                    s.window_detected = true;
                    changed = true;
                    just_detected = true;
                }
            }

            let mut confirmed = false;
            let mut total_buttons = 0usize;

            'win_loop: for window in target_windows {
                // Native COM TreeScope::Descendants scan: fast and unlimited depth for Electron apps.
                let buttons = window
                    .find_all(TreeScope::Descendants, &button_cond)
                    .unwrap_or_default();
                total_buttons += buttons.len();

                for button in buttons {
                    if !button.is_enabled().unwrap_or(false) {
                        continue;
                    }
                    if !has_visible_bounds(&button) {
                        continue;
                    }

                    let btn_name = extract_button_label(&button, &true_cond);
                    let btn_lower = btn_name.to_lowercase();
                    if btn_lower.is_empty() {
                        continue;
                    }

                    let matched = button_keywords.iter().any(|kw| btn_lower.contains(kw));
                    if !matched {
                        continue;
                    }

                    if delay_before_ms > 0 {
                        thread::sleep(Duration::from_millis(delay_before_ms));
                        if !state.lock().unwrap().running {
                            break 'win_loop;
                        }
                    }

                    // 1) Try native UIA InvokePattern (works even when unfocused).
                    // 2) Fallback to focus + Enter key, then direct click.
                    let action_result = match button
                        .get_pattern::<UIInvokePattern>()
                        .and_then(|p| p.invoke())
                    {
                        Ok(_) => Ok(()),
                        Err(_) => {
                            let _ = button.set_focus();
                            button
                                .send_keys("{enter}", 10)
                                .or_else(|_| button.click())
                        }
                    };

                    match action_result {
                        Ok(_) => {
                            let now = now_time();
                            let mut s = state.lock().unwrap();
                            s.confirm_count += 1;
                            s.last_confirmed = Some(now);
                            s.push_log(format!(
                                "Đã tự động xác nhận nút \"{}\" (chờ {}ms)",
                                btn_name, cooldown_ms
                            ));
                            drop(s);
                            notify();
                            confirmed = true;
                            break 'win_loop;
                        }
                        Err(err) => {
                            let mut s = state.lock().unwrap();
                            s.push_log(format!("Lỗi xác nhận nút \"{}\": {}", btn_name, err));
                            changed = true;
                        }
                    }
                }
            }

            if just_detected && !confirmed {
                let mut s = state.lock().unwrap();
                s.push_log(format!(
                    "Đã kết nối cửa sổ Antigravity (quét thấy {} nút)",
                    total_buttons
                ));
                changed = true;
            }

            if confirmed {
                thread::sleep(Duration::from_millis(cooldown_ms));
                continue;
            }

            if changed {
                notify();
            }

            thread::sleep(Duration::from_millis(poll_ms));
        }
    });
}
