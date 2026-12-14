# Kế Hoạch Nâng Cấp NihonGO (Rust Core + Tauri v2 + Kotlin Compose)

> **Mục tiêu:** Chuyển đổi từ kiến trúc tách rời C# WPF (`apppc/`) và Java WebView (`appandroid/`) sang **1 Core Rust dùng chung + 2 Native App đồng bộ UI/UX 100%**, hoạt động **100% Offline (không AI/không API cloud)**, đạt trải nghiệm học tiếng Nhật **10/10**.

---

## 1. Kiến trúc & Lựa chọn đã chốt

| Hạng mục | Quyết định đã chốt | Lý do & Giá trị mang lại |
| :--- | :--- | :--- |
| **Core dùng chung** | **Rust (`nihongo-core/`)** | 1 bộ logic duy nhất cho Search FTS5, FSRS v5, Romaji IME, chia thể động từ, LAN Sync; không lặp code |
| **UI PC Desktop** | **Tauri v2 (`apppc-rs/`)** | Backend Rust gọi trực tiếp `nihongo-core` (không tốn chi phí FFI), Frontend HTML/CSS/TS vẽ `<ruby>` Furigana, Pitch Accent SVG và animation 3D mượt tuyệt đối |
| **UI Android** | **Kotlin + Jetpack Compose (`appandroid-kt/`)** | Thay hoàn toàn `WebView`, đạt 120Hz Native, Material 3, Haptic feedback, Widget & Notification |
| **Chế độ AI** | **100% Offline — Không AI** | Không dùng LLM/API key hay mạng; biến phần phân biệt từ dễ nhầm & phân tích cấu tạo từ thành module **So sánh từ & Ngữ cảnh cục bộ** tức thì |
| **Cấu trúc thư mục** | **Tạo thư mục mới song song** | Giữ nguyên `apppc/` và `appandroid/` cũ làm dự phòng trong suốt quá trình phát triển |
| **Đồng bộ UI & Icon** | **Design System + Icon Set đồng nhất 2 nền tảng** | Chung bảng màu, typography, luồng màn hình, bộ icon UI vector và App Icon chuẩn cho cả Windows & Android |

---

## 2. Đánh giá hiện trạng & So sánh đối thủ

### Hiện trạng codebase cũ
- **PC (`apppc/NihonGO.cs`):** C# WPF 2.551 dòng, lưu tiến độ tại `apppc/user_progress.json`; chưa có TTS, chưa có Dark Mode, chưa có SRS/Quiz/Luyện viết.
- **Android (`appandroid/`):** `MainActivity.java` bọc `WebView` tải `assets/index.html` (2.533 dòng), lưu bằng `localStorage` dễ mất dữ liệu, chưa sync với PC.
- **Dữ liệu (`vocab_data.json` & `kanji_n3_soumatome.pdf`):** Hiện có 601 từ (14 bài: Bài 1, 18–30) + tài liệu Kanji N3 Soumatome chưa được số hóa vào app.
- **Toolchain sẵn có trên máy:** `rustc`, `cargo`, Android SDK (`platforms`, `build-tools`, `cmdline-tools`, `platform-tools`), JDK 21 (sẽ dùng Gradle Wrapper cho Kotlin).

### Benchmark đối thủ để đạt trải nghiệm 10/10

| App đối thủ | Điểm mạnh đáng học | Điểm yếu của đối thủ | NihonGO mới vượt trội bằng gì? |
| :--- | :--- | :--- | :--- |
| **Anki / AnkiDroid** | Thuật toán SRS (FSRS) cực mạnh, thống kê sâu | UI cũ/khô khan, tự tìm deck, thiếu Hán Việt/giải thích tiếng Việt | **FSRS v5 tích hợp sẵn** trong UI hiện đại, có sẵn Hán Việt & ghi chú ngữ cảnh tiếng Việt |
| **Mazii** | Tra cứu Việt–Nhật tốt, vẽ Kanji tay, nhiều ví dụ | Nhiều quảng cáo ở bản free, thao tác nặng, SRS yếu | **0ms Offline-first**, không quảng cáo, tốc độ tra cứu SQLite FTS5 bằng Rust |
| **WaniKani / Renshuu** | Gõ chủ động (Active Recall Typing), học Kanji theo bộ thủ, gamification | Giao diện tiếng Anh, chi phí cao | **Gõ Romaji→Kana trực tiếp**, liên kết giáo trình + Kanji N3 Soumatome + Hán Việt |
| **MochiMochi** | UX mượt, hiệu ứng/haptic vui nhộn, nhắc "thời điểm vàng" | Ít tính năng tra cứu từ điển chuyên sâu | **Micro-interactions + Haptic + Widget/Notification** nhắc đúng thời điểm sắp quên theo FSRS |
| **Takoboto** | Mở app tức thì, có **Pitch Accent** & bảng chia thể động từ | Thiếu hệ thống ôn tập theo bài & phân biệt cặp từ dễ nhầm | Hiển thị **Pitch Accent + Furigana Ruby + Chia 12 thể động từ** + **Cặp từ dễ nhầm** tức thì |

---

## 3. Cấu trúc thư mục mới & Hệ thống thiết kế đồng bộ

```text
Japanese/
├── shared-design/         # Nguồn chân lý chung cho UI & Icon (Design Tokens JSON, SVG master icons, App Icon)
├── nihongo-core/          # Rust Core crate (SQLite FTS5, FSRS v5, Japanese NLP/IME, LAN Sync, UniFFI)
├── apppc-rs/              # App PC Tauri v2 (Rust backend + Frontend đồng bộ Design System + Windows .ico/Tray)
├── appandroid-kt/         # App Android Kotlin + Jetpack Compose + Material 3 (UniFFI .so + Adaptive Icon)
├── apppc/                 # [Dự phòng] Bản C# WPF cũ
└── appandroid/            # [Dự phòng] Bản Java WebView cũ
```

### A. Đồng bộ UI/UX giữa PC (Tauri v2) & Android (Jetpack Compose)
- **Design Tokens chung (`shared-design/tokens.json`):**
  - Palette **Aizome Indigo & Sakura Coral** (`#3730A3`, `#4F46E5`, `#6366F1`, `#F43F5E`/`#FB7185`) cho cả **Light Mode** và **Dark Mode**.
  - Thống nhất tỷ lệ bo góc (`12dp`/`16dp`/`24dp`), hệ thống khoảng cách (`4/8/12/16/24`), thang chữ tiếng Nhật (`Noto Sans JP` / system JP) và màu trạng thái FSRS (`Quên`: Đỏ, `Khó`: Vàng hổ phách, `Tốt`: Xanh lục, `Dễ`: Chàm).
- **Cấu trúc 5 màn hình đồng nhất (Responsive Layout):**
  - *Android:* Bottom Navigation Bar (5 tab) + Bottom Sheet chi tiết từ.
  - *PC Tauri:* Navigation Rail/Sidebar bên trái (5 tab) + Split-Pane danh sách/chi tiết + phím tắt bàn phím toàn diện.
  1. **Hôm nay (SRS Home):** Số thẻ đến hạn, nút "Ôn nhanh 5 phút", chuỗi Streak + Heatmap học tập 30 ngày.
  2. **Tra cứu & Phân biệt (Dictionary):** Instant search FTS5, Furigana Ruby, đường Pitch Accent, bảng chia 12+ thể động từ, đọc 2 tốc độ (`1.0x` / `0.7x`), **Canvas vẽ tay Kanji**, và mục **Cặp từ dễ nhầm** (offline, mở rộng từ 7 cặp lên toàn bộ các cặp dễ nhầm N5–N3).
  3. **Luyện tập (4 chế độ):**
     - *SRS Flashcard:* Lật thẻ 3D mượt, chấm 4 mức FSRS, auto-play audio.
     - *Quiz đa dạng:* Trắc nghiệm 4 lựa chọn, nghe-chọn nghĩa, điền từ vào câu ví dụ, ghép cặp.
     - *Active Typing:* Nhập Romaji → Kana ngay trên app để rèn nhớ mặt chữ & âm đọc.
     - *Luyện viết Kanji:* Tô theo thứ tự nét chuẩn (KanjiVG) trên Canvas.
  4. **Khóa học & Kanji Hub:** 14 bài từ vựng + bộ **Kanji N3 Soumatome** (trích xuất từ `kanji_n3_soumatome.pdf`) liên kết chéo 2 chiều với từ vựng.
  5. **Thống kê & Đồng bộ:** Tỷ lệ ghi nhớ, danh sách Leech words (từ hay quên), **LAN Wi-Fi Sync PC ↔ Android** (quét mã QR / 1 chạm, không qua internet), Import tiến độ cũ (`user_progress.json` / backup).

### B. Hệ thống Icon cho cả 2 môi trường (`shared-design/icons/`)
1. **App Icon (Thương hiệu thống nhất):** Kế thừa và nâng cấp motif cổng Torii / sách mở **Aizome Indigo (`#3730A3`–`#4F46E5`)** + chấm **Sakura Coral (`#FB7185`)** từ `appandroid/res/drawable/ic_launcher.xml`:
   - **PC Windows (`apppc-rs/src-tauri/icons/`):** Sinh tự động từ file SVG gốc thành `icon.ico` (đầy đủ kích thước 16, 24, 32, 48, 64, 128, 256px cho file `.exe`, Taskbar, Alt+Tab, Shortcut), `32x32.png`, `128x128.png`, `128x128@2x.png`, và **Tray Icon** riêng (tối ưu cho nền Taskbar tối/sáng khi app chạy nền đón phím tắt `Ctrl+Shift+J`).
   - **Android (`appandroid-kt/app/src/main/res/mipmap-*/`):** Triển khai chuẩn **Adaptive Icon (`mipmap-anydpi-v26`)** gồm `ic_launcher.xml` & `ic_launcher_round.xml` với 3 lớp tách biệt: `ic_launcher_background` (Indigo gradient), `ic_launcher_foreground` (Torii + Sakura dot căn vùng an toàn 66/108dp), và `ic_launcher_monochrome` (hỗ trợ **Themed Icons** trên Android 13+), kèm fallback PNG cho các mật độ màn hình `mdpi` → `xxxhdpi`.
2. **UI Icon Set đồng bộ (thay thế emoji thô trên nút bấm):**
   - Xuất từ 1 bộ SVG vector nét `2px` bo tròn (tương thích 1-1 giữa SVG trong Tauri Frontend và Jetpack Compose `ImageVector` / `VectorDrawable` trên Android) cho toàn bộ điều hướng, loa phát âm, bookmark sao, trộn thẻ, lật thẻ, vẽ bút, đồng bộ, chế độ sáng/tối.

---

## 4. Chi tiết kỹ thuật các module

### `nihongo-core` (Rust)
- **SQLite + FTS5 (`rusqlite`):** Tách bảng `vocab`, `kanji`, `confusable_pairs`, `srs_cards`, `review_logs`, `app_settings`.
- **FSRS v5 Engine:** Lưu trạng thái `stability`, `difficulty`, `elapsed_days`, `scheduled_days`, `reps`, `lapses`, `state` (`New/Learning/Review/Relearning`).
- **Japanese Engine:** Romaji→Kana IME state machine, Furigana parser, Pitch Accent formatter, Conjugation engine (Nhóm 1/2/3, tính từ い/な).
- **LAN Sync Server/Client:** `axum` hoặc `tiny_http` chạy tạm thời khi người dùng bấm "Đồng bộ", trao đổi delta JSON theo `updated_at` timestamp (Last-Write-Wins theo từng card + gộp review log).
- **UniFFI:** Sinh binding Kotlin sạch (`nihongo_core.kt`) và build `.so` cho Android qua `cargo-ndk`.

### `apppc-rs` (Tauri v2)
- **Tauri Backend (Rust):** Gọi `nihongo-core` trực tiếp qua Tauri Commands (`#[tauri::command]`), tích hợp **Windows TTS offline** (`windows` crate / `WinRT SpeechSynthesizer`), **Global Shortcut (`Ctrl+Shift+J`)** mở cửa sổ Spotlight tra từ nhanh, **System Tray** menu.
- **Tauri Frontend:** Giao diện nhẹ (HTML/CSS/TypeScript hoặc Preact/SolidJS + Vite không framework nặng), dùng trực tiếp `shared-design/tokens.json` và `shared-design/icons/`, hỗ trợ phím tắt `Space`, `Enter`, `1/2/3/4`, `R`, mũi tên.

### `appandroid-kt` (Kotlin + Jetpack Compose)
- **Tech Stack:** Kotlin, Jetpack Compose BOM, Material 3, Navigation Compose, `TextToSpeech` (tốc độ `0.7f` & `0.95f`), `WorkManager` (nhắc ôn SRS), Glance API (Home Screen Widget), CameraX/ZXing (tùy chọn quét QR LAN Sync hoặc nhập mã IP ngắn).
- **Native Bridge:** Load `libnihongo_core.so` qua JNA/UniFFI Kotlin bindings trên `Dispatchers.IO`.

---

## 5. Lộ trình triển khai & Tiêu chuẩn kiểm chứng

### Giai đoạn 1 — `shared-design` + `nihongo-core` + Data Pipeline
1. Tạo `shared-design/` chứa `tokens.json`, `app-icon.svg` master, và bộ SVG UI icons; viết script sinh toàn bộ icon cho PC (`.ico`, `.png`, tray) & Android (Adaptive Icon XML + `mipmap-*`).
2. Tạo `nihongo-core/`: thiết kế SQLite schema, script import `vocab_data.json` (601 từ), số hóa dữ liệu từ `kanji_n3_soumatome.pdf`, tích hợp dữ liệu KanjiVG & Pitch Accent, importer cho `apppc/user_progress.json`.
3. Cài đặt Search FTS5, Fuzzy match, Romaji IME, Conjugation, FSRS v5, Confusable Pairs, LAN Sync protocol, UniFFI definitions.
- **Kiểm chứng:** `cargo test` pass 100% (unit test FSRS, IME, chia thể, search, sync merge, migration JSON) + benchmark truy vấn < 2ms.

### Giai đoạn 2 — `apppc-rs` (Tauri v2 Desktop)
1. Khởi tạo Tauri v2 project trong `apppc-rs/`, gắn bộ icon Windows & System Tray.
2. Cài đặt Tauri Commands nối `nihongo-core`, Windows TTS offline, Global Hotkey `Ctrl+Shift+J` (Spotlight popup).
3. Dựng giao diện 5 tab đồng bộ 100% Design Tokens với Android + phím tắt bàn phím + Dark/Light mode.
- **Kiểm chứng:** `cargo tauri build` tạo bản `.exe`/installer sạch, test khởi động, TTS tiếng Nhật, import `user_progress.json`, UI flow các chế độ học.

### Giai đoạn 3 — `appandroid-kt` (Kotlin + Jetpack Compose)
1. Khởi tạo Gradle Kotlin project trong `appandroid-kt/`, gắn Adaptive Icon (`ic_launcher`, `ic_launcher_round`, `ic_launcher_monochrome`) và Vector UI icons.
2. Biên dịch `nihongo-core` sang Android `.so` bằng `cargo-ndk` và kết nối qua UniFFI Kotlin.
3. Xây 5 tab Compose Material 3 đồng bộ UI với PC, Canvas luyện viết Kanji, Android TTS (`0.7x`/`1.0x`), Haptic feedback, Home Widget & `WorkManager`.
- **Kiểm chứng:** Chạy JUnit + Compose UI test, build `NihonGO.apk` cài kiểm thử thực tế trên máy/emulator.

### Giai đoạn 4 — LAN Sync & Hoàn thiện 10/10
1. Kết nối và kiểm thử **LAN Wi-Fi Sync** hai chiều giữa `apppc-rs` và `appandroid-kt`.
2. Tinh chỉnh micro-animations, hiệu năng cuộn danh sách, độ chính xác nhận diện nét Kanji, export/import file backup `.nihongo`.
- **Kiểm chứng:** Test đồng bộ thực tế PC ↔ Android nhiều vòng không mất/lệch thẻ SRS; xác nhận `apppc/` và `appandroid/` cũ không bị ảnh hưởng.
