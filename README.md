# AutoConfirm Antigravity (Windows)

Ứng dụng Windows viết bằng **Rust** (`tao` + `wry` WebView2 + `tray-icon` + Windows UI Automation) giúp tự động phát hiện cửa sổ **Antigravity** và nhấn phím **Enter** khi xuất hiện nút **Confirm**.

## Tính năng nổi bật

- **Giao diện hiện đại, sạch sẽ (Clean Monochrome):** Hỗ trợ chuyển đổi trực tiếp giữa **Light Mode (trắng)** và **Dark Mode (đen)**, lưu cấu hình tự động.
- **Chạy nền System Tray:** Đóng cửa sổ sẽ tự thu gọn xuống khay hệ thống; click biểu tượng tray để mở lại, click chuột phải để Tạm dừng / Tiếp tục hoặc Thoát hoàn toàn.
- **Theo dõi trực tiếp:** Hiển thị trạng thái phát hiện cửa sổ Antigravity, bộ đếm số lần tự động xác nhận và nhật ký hoạt động theo thời gian thực.
- **Tùy chỉnh linh hoạt:** Chỉnh từ khóa cửa sổ, từ khóa nút, chu kỳ quét (ms), thời gian nghỉ chống lặp (ms), khởi động ẩn dưới Tray và tự động chạy cùng Windows.
- **Cài đặt như app Windows chuẩn:** Đi kèm bộ cài Inno Setup (`AntigravityAutoConfirm-Setup-0.2.0.exe`) có Start Menu, Desktop shortcut và Uninstaller.

## Tải file `.exe` đã build sẵn

Mở tab **Actions** → chọn lần chạy mới nhất của **Build Windows EXE & Installer** → tải ở mục **Artifacts**:
- `antigravity-auto-confirm-installer` — bộ cài đặt `AntigravityAutoConfirm-Setup-0.2.0.exe`.
- `antigravity-auto-confirm-portable` — bản chạy trực tiếp `antigravity-auto-confirm.exe`.

## Tự build từ mã nguồn

```powershell
cargo build --release
iscc installer.iss
```
