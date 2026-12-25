#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod icon;
mod updater;
mod watcher;

use config::AppConfig;
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Icon as WindowIcon, WindowBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon as TrayIconImage, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use watcher::{spawn_watcher, AppState};
use wry::WebViewBuilder;

enum UserEvent {
    TrayIcon(TrayIconEvent),
    Menu(MenuEvent),
    Ipc(String),
    StateUpdated,
    Toast(String),
    QuitForUpdate,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcMessage {
    Ready,
    ToggleRunning,
    SetTheme { theme: String },
    SaveConfig { config: AppConfig },
    MinimizeToTray,
    ClearLogs,
    CheckUpdate,
    InstallUpdate,
    Quit,
}

fn push_state_to_webview(webview: &wry::WebView, state: &Arc<Mutex<AppState>>) {
    if let Ok(guard) = state.lock() {
        if let Ok(json) = serde_json::to_string(&*guard) {
            let script = format!("window.__onState && window.__onState({});", json);
            let _ = webview.evaluate_script(&script);
        }
    }
}

fn push_toast(webview: &wry::WebView, message: &str) {
    if let Ok(json) = serde_json::to_string(message) {
        let script = format!("window.__onToast && window.__onToast({});", json);
        let _ = webview.evaluate_script(&script);
    }
}

fn spawn_update_check(
    state: Arc<Mutex<AppState>>,
    proxy: EventLoopProxy<UserEvent>,
    notify_when_latest: bool,
) {
    thread::spawn(move || {
        match updater::check_for_update() {
            Ok(Some(info)) => {
                let ver = info.latest_version.clone();
                if let Ok(mut s) = state.lock() {
                    s.update_available = Some(info);
                    s.push_log(format!("Phát hiện phiên bản mới v{} trên GitHub", ver));
                }
                let _ = proxy.send_event(UserEvent::StateUpdated);
                if notify_when_latest {
                    let _ = proxy.send_event(UserEvent::Toast(format!("Có bản mới v{}", ver)));
                }
            }
            Ok(None) => {
                if notify_when_latest {
                    let _ = proxy.send_event(UserEvent::Toast("Bạn đang dùng bản mới nhất".to_string()));
                }
            }
            Err(err) => {
                if notify_when_latest {
                    let _ = proxy.send_event(UserEvent::Toast(err));
                }
            }
        }
    });
}

fn main() -> wry::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let launched_minimized = args.iter().any(|a| a == "--minimized");

    let cfg = AppConfig::load();
    let start_hidden = launched_minimized || cfg.start_minimized;
    let state = Arc::new(Mutex::new(AppState::new(cfg)));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();

    let proxy_tray = event_loop.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |event| {
        let _ = proxy_tray.send_event(UserEvent::TrayIcon(event));
    }));

    let proxy_menu = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(move |event| {
        let _ = proxy_menu.send_event(UserEvent::Menu(event));
    }));

    let (rgba, width, height) = icon::generate_rgba_icon();
    let window_icon = WindowIcon::from_rgba(rgba.clone(), width, height).ok();
    let tray_icon_img = TrayIconImage::from_rgba(rgba, width, height)
        .expect("Failed to create tray icon");

    let window = WindowBuilder::new()
        .with_title("AutoConfirm Antigravity")
        .with_inner_size(LogicalSize::new(390.0, 350.0))
        .with_min_inner_size(LogicalSize::new(360.0, 330.0))
        .with_window_icon(window_icon)
        .with_visible(!start_hidden)
        .build(&event_loop)
        .expect("Failed to create window");

    let proxy_ipc = event_loop.create_proxy();
    let webview = WebViewBuilder::new()
        .with_html(include_str!("../ui/index.html"))
        .with_ipc_handler(move |req| {
            let _ = proxy_ipc.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .build(&window)?;

    // System Tray Menu
    let tray_menu = Menu::new();
    let item_open = MenuItem::new("Mở AutoConfirm", true, None);
    let item_toggle = MenuItem::new("Tạm dừng theo dõi", true, None);
    let item_quit = MenuItem::new("Thoát hoàn toàn", true, None);

    let _ = tray_menu.append(&item_open);
    let _ = tray_menu.append(&item_toggle);
    let _ = tray_menu.append(&PredefinedMenuItem::separator());
    let _ = tray_menu.append(&item_quit);

    let _tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip("AutoConfirm Antigravity — Đang theo dõi")
        .with_icon(tray_icon_img)
        .build()
        .expect("Failed to create system tray icon");

    // Start background UIA watcher
    let proxy_watcher = event_loop.create_proxy();
    spawn_watcher(Arc::clone(&state), move || {
        let _ = proxy_watcher.send_event(UserEvent::StateUpdated);
    });

    // Auto check for GitHub updates on startup (after a short delay)
    {
        let st = Arc::clone(&state);
        let px = event_loop.create_proxy();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(1500));
            spawn_update_check(st, px, false);
        });
    }

    let proxy_main = event_loop.create_proxy();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::UserEvent(UserEvent::StateUpdated) => {
                push_state_to_webview(&webview, &state);
            }
            Event::UserEvent(UserEvent::Toast(msg)) => {
                push_toast(&webview, &msg);
            }
            Event::UserEvent(UserEvent::QuitForUpdate) => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::TrayIcon(tray_ev)) => {
                let should_show = matches!(
                    tray_ev,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } | TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    }
                );
                if should_show {
                    window.set_minimized(false);
                    window.set_visible(true);
                    window.set_focus();
                    push_state_to_webview(&webview, &state);
                }
            }
            Event::UserEvent(UserEvent::Menu(menu_ev)) => {
                if menu_ev.id == item_open.id() {
                    window.set_minimized(false);
                    window.set_visible(true);
                    window.set_focus();
                    push_state_to_webview(&webview, &state);
                } else if menu_ev.id == item_toggle.id() {
                    let is_running = {
                        let mut s = state.lock().unwrap();
                        s.running = !s.running;
                        let msg = if s.running {
                            "Đã tiếp tục theo dõi từ System Tray"
                        } else {
                            "Đã tạm dừng từ System Tray"
                        };
                        s.push_log(msg);
                        s.running
                    };
                    item_toggle.set_text(if is_running {
                        "Tạm dừng theo dõi"
                    } else {
                        "Tiếp tục theo dõi"
                    });
                    push_state_to_webview(&webview, &state);
                } else if menu_ev.id == item_quit.id() {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                if let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) {
                    match msg {
                        IpcMessage::Ready => {
                            push_state_to_webview(&webview, &state);
                        }
                        IpcMessage::ToggleRunning => {
                            let is_running = {
                                let mut s = state.lock().unwrap();
                                s.running = !s.running;
                                let log = if s.running {
                                    "Đã bắt đầu theo dõi"
                                } else {
                                    "Đã tạm dừng theo dõi"
                                };
                                s.push_log(log);
                                s.running
                            };
                            item_toggle.set_text(if is_running {
                                "Tạm dừng theo dõi"
                            } else {
                                "Tiếp tục theo dõi"
                            });
                            push_state_to_webview(&webview, &state);
                        }
                        IpcMessage::SetTheme { theme } => {
                            let mut s = state.lock().unwrap();
                            s.config.theme = theme;
                            s.config.save();
                        }
                        IpcMessage::SaveConfig { config: new_cfg } => {
                            let mut s = state.lock().unwrap();
                            new_cfg.save();
                            s.config = new_cfg;
                            s.push_log("Đã cập nhật cài đặt");
                            drop(s);
                            push_state_to_webview(&webview, &state);
                        }
                        IpcMessage::MinimizeToTray => {
                            window.set_visible(false);
                        }
                        IpcMessage::ClearLogs => {
                            let mut s = state.lock().unwrap();
                            s.logs.clear();
                            drop(s);
                            push_state_to_webview(&webview, &state);
                        }
                        IpcMessage::CheckUpdate => {
                            spawn_update_check(Arc::clone(&state), proxy_main.clone(), true);
                        }
                        IpcMessage::InstallUpdate => {
                            let url_opt = {
                                let mut s = state.lock().unwrap();
                                if s.updating {
                                    None
                                } else {
                                    let url = s
                                        .update_available
                                        .as_ref()
                                        .map(|info| info.download_url.clone());
                                    if url.is_some() {
                                        s.updating = true;
                                    }
                                    url
                                }
                            };
                            if let Some(url) = url_opt {
                                push_state_to_webview(&webview, &state);
                                let st = Arc::clone(&state);
                                let px = proxy_main.clone();
                                thread::spawn(move || {
                                    match updater::download_and_install(&url) {
                                        Ok(_) => {
                                            let _ = px.send_event(UserEvent::QuitForUpdate);
                                        }
                                        Err(err) => {
                                            if let Ok(mut s) = st.lock() {
                                                s.updating = false;
                                                s.push_log(format!("Lỗi cập nhật: {}", err));
                                            }
                                            let _ = px.send_event(UserEvent::StateUpdated);
                                            let _ = px.send_event(UserEvent::Toast(err));
                                        }
                                    }
                                });
                            }
                        }
                        IpcMessage::Quit => {
                            *control_flow = ControlFlow::Exit;
                        }
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                let close_to_tray = state.lock().unwrap().config.close_to_tray;
                if close_to_tray {
                    window.set_visible(false);
                } else {
                    *control_flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    });
}
