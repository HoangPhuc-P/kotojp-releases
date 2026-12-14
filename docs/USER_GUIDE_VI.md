# Hướng Dẫn Sử Dụng KotoJP (NihonGO v2.3)

KotoJP là bộ ứng dụng học tiếng Nhật **100% Offline** (không cần Internet, không quảng cáo, không API key), đồng bộ dữ liệu hai chiều giữa **Windows Desktop (`apppc-rs`)** và **Android (`appandroid-kt`)**.

---

## 1. Năm Màn Hình Chính

### 1. Hôm nay (SRS Home)
- Theo dõi số thẻ đến hạn hôm nay theo thuật toán **FSRS v5**.
- Nút **Ôn nhanh 5 phút** để bắt đầu ngay hàng đợi thẻ đến hạn.
- Xem chuỗi ngày học liên tiếp (**Streak**) và **Heatmap 30 ngày**.

### 2. Tra cứu & Phân biệt (Dictionary)
- **Tìm kiếm tức thì (< 2ms):** Hỗ trợ gõ Kanji (`選挙`), Hiragana (`せんきょ`), Romaji (`senkyo`), âm Hán Việt (`TUYỂN CỬ`), hoặc nghĩa tiếng Việt không dấu (`bau cu`).
- **Chi tiết từ vựng:** Hiển thị Furigana, đường Pitch Accent, bảng chia 12 thể động từ/tính từ, phát âm 2 tốc độ (`1.0x` / `0.7x` chậm).
- **Cặp từ dễ nhầm & Trợ lý Offline:** So sánh hơn 20 cặp từ dễ nhầm N5–N3 (như `教師` vs `先生`, `建設` vs `建築`, `通訳` vs `翻訳`,...).
- **Nhận diện chữ viết tay Kanji:** Vẽ trực tiếp lên canvas để tìm Kanji theo nét.

### 3. Luyện tập (4 chế độ)
1. **SRS Flashcard:** Thẻ lật 3D kèm dự báo khoảng thời gian cho 4 mức chấm (`Quên`, `Khó`, `Tốt`, `Dễ`).
   - *Phím tắt PC:* `Space`/`Enter` (lật thẻ), `1`/`2`/`3`/`4` (chấm FSRS), `R` (nghe lại), `←`/`→` (chuyển thẻ).
2. **Quiz đa dạng:** Trắc nghiệm nghĩa, nghe-chọn nghĩa, điền từ.
3. **Active Typing:** Gõ Romaji chuyển trực tiếp thành Hiragana/Katakana.
4. **Luyện viết Kanji:** Tô theo thứ tự nét chuẩn (KanjiVG) kèm chấm điểm từng nét.

### 4. Khóa học & Kanji Hub
- 14 bài từ vựng N3 (601 từ) theo dõi tiến độ từng bài.
- 741 chữ Kanji (bao gồm 336 chữ Kanji N3 Soumatome) liên kết chéo với từ vựng chứa chữ đó.

### 5. Thống kê & Đồng bộ (LAN Wi-Fi Sync)
- Xem danh sách **Leech Words** (từ hay quên nhiều lần).
- **Đồng bộ LAN PC ↔ Android:**
  1. Trên 1 thiết bị (ví dụ PC), bấm **Bắt đầu Server đồng bộ** để hiện địa chỉ IP:Port (ví dụ `192.168.1.10:47890`).
  2. Trên thiết bị còn lại (Android cùng mạng Wi-Fi), nhập địa chỉ đó và bấm **Đồng bộ ngay**.
  3. Tiến độ FSRS và lịch sử ôn tập được gộp hai chiều an toàn.
- **Sao lưu & Khôi phục:** Xuất/nhập file `.nihongo` hoặc nhập `user_progress.json` từ bản v1 cũ.

---

## 2. Phím Tắt Nhanh Trên Windows Desktop

- `Ctrl + Shift + J`: Mở nhanh cửa sổ **Spotlight** tra từ ở bất kỳ đâu (khi app chạy nền dưới System Tray).

---

## 3. Cập Nhật Ứng Dụng 1-Click Từ GitHub (PC & Android)

Cả **KotoJP PC** và **KotoJP Android** đều tích hợp sẵn tính năng tự kiểm tra và cập nhật chỉ với **1 lần bấm**, **không cần nhập tên repo hay token** và **không cần bật Tùy chọn nhà phát triển / Gỡ lỗi USB** (an toàn tuyệt đối cho app ngân hàng).

### Cách cập nhật (giống nhau trên PC và Android):
1. Mở **Tab 5 (Thống kê)** → thẻ **Cập nhật ứng dụng**.
2. Bấm **Kiểm tra cập nhật**.
3. Nếu có bản mới (đã hiển thị `✓ Đã xác thực chữ ký`), bấm **Cập nhật ngay**:
   - **Trên Windows PC:** App tự tải, kiểm tra chữ ký Ed25519 + SHA-256 + chạy thử `--self-test`, sau đó tự thay thế và khởi động lại phiên bản mới (toàn bộ dữ liệu học tập được giữ nguyên; tự động khôi phục bản cũ nếu có sự cố).
   - **Trên Android:** App tự tải, kiểm tra chữ ký Ed25519 + SHA-256 + khớp chữ ký gói cài đặt rồi mở trình cài đặt Android. *(Lần đầu cài từ app, chỉ cần bật quyền "Cài đặt ứng dụng không xác định" cho riêng KotoJP 1 lần duy nhất; mọi dữ liệu & tiến độ FSRS được giữ nguyên 100%).*

### Mở cổng Windows Firewall cho Đồng bộ LAN Wi-Fi (tùy chọn)
- Nếu dùng tính năng **Đồng bộ LAN Wi-Fi (PC ↔ Android)** ở Tab 5 mà Windows Firewall chặn kết nối, chạy 1 lần script:
  ```powershell
  powershell -ExecutionPolicy Bypass -File .\scripts\open-lan-sync-firewall.ps1
  ```
