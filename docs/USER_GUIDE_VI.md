# Hướng Dẫn Sử Dụng KotoJP

KotoJP là ứng dụng học tiếng Nhật **100% không cần mạng** (không quảng cáo, không theo dõi), đồng bộ dữ liệu hai chiều giữa **Windows Desktop (`apppc-rs`)** và **Android (`appandroid-kt`)**.

---

## 1. Năm Màn Hình Chính

### 1. Hôm nay
- Chọn nhịp học phù hợp cho người mới (`10`, `20`, hoặc `30` thẻ mỗi ngày).
- Nút **Ôn nhanh 5 phút** để ôn ngay những từ sắp quên.
- Theo dõi chuỗi ngày học liên tiếp và **Biểu đồ chuyên cần 30 ngày**.

### 2. Tra cứu
- **Tìm kiếm tức thì:** Hỗ trợ gõ Kanji (`選挙`), Hiragana (`せんきょ`), Romaji (`senkyo`), âm Hán Việt (`TUYỂN CỬ`), hoặc nghĩa tiếng Việt không dấu (`bau cu`).
- **Chi tiết từ vựng:** Hiển thị Furigana căn chuẩn trên từng Kanji (bấm vào Kanji để tập viết ngay), biểu đồ trọng âm kèm giải thích, bảng chia 12 thể ngữ pháp, phát âm 2 tốc độ (`Nghe` / `Đọc chậm`), và công tắc bật/tắt **Romaji** cho người mới.
- **Dễ nhầm (26+) & Hỏi nhanh:** So sánh các cặp từ dễ nhầm N5–N3 (như `教師` vs `先生`, `建設` vs `建築`, `通訳` vs `翻訳`,...).
- **Vẽ tay Kanji:** Vẽ trực tiếp để nhận diện chữ Kanji theo nét.

### 3. Luyện tập (4 chế độ)
1. **Thẻ ghi nhớ:** Thẻ lật mượt kèm 4 mức chấm dễ hiểu (`Quên rồi`, `Hơi khó`, `Nhớ tốt`, `Quá dễ`).
   - *Phím tắt PC:* `Space` (lật thẻ), `1`/`2`/`3`/`4` (chấm mức nhớ), `A` (nghe lại), `R` (trộn thẻ), `S` (yêu thích).
2. **Trắc nghiệm:** Chọn nghĩa, chọn cách đọc, nghe hiểu, điền vào câu.
3. **Gõ tiếng Nhật:** Gõ Romaji chuyển trực tiếp thành chữ Kana.
4. **Tập viết Kanji:** Tô theo thứ tự nét chuẩn kèm **Xem mẫu nét** chạy hoạt ảnh và chấm điểm từng nét.

### 4. Khóa học
- 14 bài từ vựng N3 (601 từ) theo dõi tiến độ từng bài.
- Bảng Kanji N3 (741 chữ) liên kết chéo với từ vựng chứa chữ đó và nút **Tập viết chữ này**.

### 5. Thống kê
- Xem danh sách **Từ hay quên** và bấm **Ôn ngay nhóm này** để ôn tập trung.
- **Đồng bộ PC ↔ Điện thoại (Wi-Fi):**
  1. Trên 1 thiết bị, bấm **Bật kết nối Wi-Fi** để lấy địa chỉ IP:Port (ví dụ `192.168.1.10:47890`).
  2. Trên thiết bị còn lại cùng mạng Wi-Fi, nhập địa chỉ đó và bấm **Đồng bộ ngay**.
- **Sao lưu & Khôi phục:** Xuất/nhập file `.kotojp` (hỗ trợ nhập cả dữ liệu backup hoặc `user_progress.json` từ các phiên bản cũ).

---

## 2. Phím Tắt Nhanh Trên Windows Desktop

- `Ctrl + Shift + J` (hoặc `Ctrl + K` trong app): Mở nhanh cửa sổ **Tra nhanh** ở bất kỳ đâu khi app đang chạy dưới khay hệ thống.

---

## 3. Cập Nhật Ứng Dụng 1-Click Từ GitHub (PC & Android)

1. Mở **Tab 5 (Thống kê)** → thẻ **Cập nhật ứng dụng**.
2. Bấm **Kiểm tra cập nhật**.
3. Nếu có bản mới (hiển thị `Đã xác thực chữ ký`), bấm **Cập nhật ngay**:
   - **Trên Windows PC:** App tự tải, kiểm tra chữ ký Ed25519 + SHA-256 + chạy thử `--self-test`, sau đó tự thay thế và khởi động lại phiên bản mới (tự động khôi phục bản cũ nếu có sự cố).
   - **Trên Android:** App tự tải, kiểm tra chữ ký Ed25519 + SHA-256 + khớp chữ ký gói cài đặt rồi mở trình cài đặt Android.

### Mở cổng Windows Firewall cho Đồng bộ Wi-Fi (tùy chọn)
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\open-lan-sync-firewall.ps1
```
