use std::env;
use std::thread;
use std::time::Duration;
use uiautomation::controls::ControlType;
use uiautomation::UIAutomation;

struct Config {
    window_keyword: String,
    button_keyword: String,
    poll_interval: Duration,
    cooldown: Duration,
}

impl Config {
    fn from_env() -> Self {
        let window_keyword =
            env::var("WINDOW_KEYWORD").unwrap_or_else(|_| "Antigravity".to_string());
        let button_keyword =
            env::var("BUTTON_KEYWORD").unwrap_or_else(|_| "Confirm".to_string());
        let poll_ms: u64 = env::var("POLL_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(500);
        let cooldown_ms: u64 = env::var("COOLDOWN_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1500);

        Self {
            window_keyword,
            button_keyword,
            poll_interval: Duration::from_millis(poll_ms),
            cooldown: Duration::from_millis(cooldown_ms),
        }
    }
}

fn main() -> uiautomation::Result<()> {
    let config = Config::from_env();
    let automation = UIAutomation::new()?;
    let root = automation.get_root_element()?;

    println!(
        "Đang theo dõi cửa sổ chứa \"{}\" và nút \"{}\" (mỗi {}ms)...",
        config.window_keyword,
        config.button_keyword,
        config.poll_interval.as_millis()
    );
    println!("Nhấn Ctrl+C để dừng.");

    loop {
        let window_matcher = automation
            .create_matcher()
            .from(root.clone())
            .depth(1)
            .timeout(0)
            .control_type(ControlType::Window)
            .contains_name(&config.window_keyword);

        if let Ok(window) = window_matcher.find_first() {
            let button_matcher = automation
                .create_matcher()
                .from(window)
                .timeout(0)
                .control_type(ControlType::Button)
                .contains_name(&config.button_keyword);

            if let Ok(button) = button_matcher.find_first() {
                let is_enabled = button.is_enabled().unwrap_or(false);
                let is_offscreen = button.is_offscreen().unwrap_or(false);

                if is_enabled && !is_offscreen {
                    let name = button.get_name().unwrap_or_default();
                    println!("Phát hiện nút \"{}\", đang gửi phím Enter...", name);

                    let _ = button.set_focus();
                    if let Err(err) = button.send_keys("{enter}", 10) {
                        eprintln!("Lỗi khi gửi phím Enter: {}", err);
                    } else {
                        thread::sleep(config.cooldown);
                        continue;
                    }
                }
            }
        }

        thread::sleep(config.poll_interval);
    }
}
