use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io;
use std::process::Command;

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/picoplay-vn/AutoConfirm-Antigravity-Win/releases/latest";

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub download_url: String,
    pub release_url: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

fn parse_semver(v: &str) -> (u32, u32, u32) {
    let clean = v.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts
        .next()
        .and_then(|s| s.split('-').next())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (major, minor, patch)
}

pub fn check_for_update() -> Result<Option<UpdateInfo>, String> {
    let resp = ureq::get(LATEST_RELEASE_API)
        .set("User-Agent", "AutoConfirm-Antigravity-Updater")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Không thể kết nối GitHub: {}", e))?;

    let release: GitHubRelease = resp
        .into_json()
        .map_err(|e| format!("Lỗi đọc dữ liệu release: {}", e))?;

    let current = parse_semver(CURRENT_VERSION);
    let latest = parse_semver(&release.tag_name);

    if latest <= current {
        return Ok(None);
    }

    let setup_asset = release
        .assets
        .iter()
        .find(|a| a.name.contains("Setup") && a.name.ends_with(".exe"))
        .or_else(|| release.assets.iter().find(|a| a.name.ends_with(".exe")));

    let Some(asset) = setup_asset else {
        return Ok(None);
    };

    Ok(Some(UpdateInfo {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: release.tag_name.trim_start_matches('v').to_string(),
        download_url: asset.browser_download_url.clone(),
        release_url: release.html_url,
    }))
}

pub fn download_and_install(download_url: &str) -> Result<(), String> {
    let resp = ureq::get(download_url)
        .set("User-Agent", "AutoConfirm-Antigravity-Updater")
        .call()
        .map_err(|e| format!("Lỗi tải bộ cài: {}", e))?;

    let temp_path = std::env::temp_dir().join("AntigravityAutoConfirm-Setup-update.exe");
    let mut file = File::create(&temp_path)
        .map_err(|e| format!("Không thể tạo file tạm: {}", e))?;

    let mut reader = resp.into_reader();
    io::copy(&mut reader, &mut file)
        .map_err(|e| format!("Lỗi lưu bộ cài: {}", e))?;
    drop(file);

    Command::new(&temp_path)
        .args(["/SILENT", "/CLOSEAPPLICATIONS", "/RESTARTAPPLICATIONS"])
        .spawn()
        .map_err(|e| format!("Không thể chạy bộ cài cập nhật: {}", e))?;

    Ok(())
}
