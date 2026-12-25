# AutoConfirm Antigravity (Windows)

Tool nhỏ viết bằng Rust (sử dụng Windows UI Automation) để tự động phát hiện cửa sổ **Antigravity** đang chạy, khi xuất hiện nút **Confirm** sẽ tự động focus và nhấn phím **Enter**.

## Tải file `.exe` đã build sẵn

Mỗi lần push code lên `main` hoặc chạy thủ công workflow **Build Windows EXE & Installer** trong tab **Actions**, GitHub Actions sẽ tự động build 2 file:

1. `antigravity-auto-confirm.exe` — bản portable chạy trực tiếp.
2. `AntigravityAutoConfirm-Setup-0.1.0.exe` — bộ cài Windows (tạo shortcut Start Menu, Desktop, tùy chọn chạy cùng Windows và Uninstaller).

## Tự build trên máy

### 1. Build file chạy trực tiếp (`.exe`)

```powershell
cargo build --release
.\target\release\antigravity-auto-confirm.exe
```

### 2. Build bộ cài Windows (`Setup.exe`)

Cài [Inno Setup 6](https://jrsoftware.org/isinfo.php), sau đó chạy:

```powershell
iscc installer.iss
```

File cài đặt sẽ được tạo tại `dist\AntigravityAutoConfirm-Setup-0.1.0.exe`.

## Tùy chỉnh qua biến môi trường (tùy chọn)

- `WINDOW_KEYWORD` (mặc định: `Antigravity`) — chuỗi cần khớp trong tiêu đề cửa sổ.
- `BUTTON_KEYWORD` (mặc định: `Confirm`) — chuỗi cần khớp trong tên nút.
- `POLL_MS` (mặc định: `500`) — chu kỳ quét (ms).
- `COOLDOWN_MS` (mặc định: `1500`) — thời gian nghỉ sau mỗi lần ấn Enter để tránh bấm lặp (ms).

Ví dụ:

```powershell
$env:POLL_MS="300"; $env:BUTTON_KEYWORD="Confirm"; .\antigravity-auto-confirm.exe
```
