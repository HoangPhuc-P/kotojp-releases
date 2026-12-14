use crate::japanese::{normalize_romaji, strip_vietnamese_diacritics};
use crate::models::{AssistantReply, ConfusablePair, VocabEntry};

/// Built-in comprehensive offline N5–N3 confusable pairs database (expanded from the 7 core pairs).
pub fn builtin_confusable_pairs() -> Vec<ConfusablePair> {
    vec![
        pair(
            "pair_kyoushi_sensei",
            "教師 (Kyoushi) vs 先生 (Sensei)",
            "Nghề nghiệp & Xưng hô",
            "教師", "きょうし", "GIÁO SƯ",
            "Danh từ chỉ NGHỀ NGHIỆP giáo viên. Chỉ dùng khi tự nói về nghề của mình hoặc nói khách quan.",
            "私は日本語の教師です。(Tôi là giáo viên tiếng Nhật.)",
            Some("vocab_30_01"),
            "先生", "せんせい", "TIÊN SINH",
            "Danh xưng TÔN KÍNH dành cho thầy cô, bác sĩ, luật sư. Dùng khi gọi hoặc nói về người khác.",
            "田中先生は親切です。(Thầy Tanaka rất tốt bụng.)",
            Some("vocab_01_01"),
            "Tuyệt đối không tự xưng mình là 先生, và không gọi trực tiếp thầy cô là 教師!",
        ),
        pair(
            "pair_kensetsu_kenchiku",
            "建設 (Kensetsu) vs 建築 (Kenchiku)",
            "Xây dựng & Công nghiệp",
            "建設", "けんせつ", "KIẾN THIẾT",
            "Xây dựng công trình CƠ SỞ HẠ TẦNG quy mô lớn: đường xá, cầu cống, sân bay, nhà máy, đập.",
            "新しい高速道路を建設する。(Xây dựng đường cao tốc mới.)",
            None,
            "建築", "けんちく", "KIẾN TRÚC",
            "Xây dựng công trình KIẾN TRÚC nhà cửa, tòa nhà, bảo tàng, nhà ở.",
            "駅前に高いビルを建築している。(Đang xây tòa nhà cao tầng trước ga.)",
            None,
            "建設 = hạ tầng lớn (đường, cầu, nhà máy); 建築 = kiến trúc nhà cửa, tòa nhà.",
        ),
        pair(
            "pair_genryou_zairyou",
            "原料 (Genryou) vs 材料 (Zairyou)",
            "Xây dựng & Công nghiệp",
            "原料", "げんりょう", "NGUYÊN LIỆU",
            "Chất liệu ban đầu BỊ BIẾN ĐỔI bản chất hóa học sau chế biến (dầu mỏ -> nhựa, lúa mạch -> bia).",
            "石油を原料にしてプラスチックを作る。(Làm nhựa từ nguyên liệu dầu mỏ.)",
            None,
            "材料", "ざいりょう", "TÀI LIỆU / VẬT LIỆU",
            "Vật liệu giữ nguyên bản chất vật lý khi chế tạo hoặc nấu ăn (gỗ làm bàn, rau thịt nấu ăn).",
            "カレーの材料を買ってくる。(Mua nguyên liệu/vật liệu nấu cà ri.)",
            None,
            "Biến đổi chất (hóa học/công nghiệp) = 原料; giữ nguyên bản chất / đồ nấu ăn = 材料.",
        ),
        pair(
            "pair_tennen_jinkou",
            "天然 (Tennen) vs 人工 (Jinkou)",
            "Khoa học & Tự nhiên",
            "天然", "てんねん", "THIÊN NHIÊN",
            "Tự nhiên có sẵn trong trời đất, không qua bàn tay con người tạo tác.",
            "天然ガス・天然温泉 (Khí thiên nhiên · Suối nước nóng tự nhiên)",
            None,
            "人工", "じんこう", "NHÂN TẠO",
            "Do con người chế tạo hoặc can thiệp tạo ra.",
            "人工衛星・人工知能 (Vệ tinh nhân tạo · Trí tuệ nhân tạo)",
            None,
            "Phân biệt 人工 (nhân tạo) với 人口 (じんこう - dân số, cùng âm đọc!).",
        ),
        pair(
            "pair_tokai_inaka",
            "都会 (Tokai) vs 田舎 (Inaka)",
            "Địa lý & Đời sống",
            "都会", "とかい", "ĐÔ HỘI",
            "Đô thị, thành phố lớn sầm uất, nhộn nhịp.",
            "若者は都会に出たがる。(Giới trẻ thường muốn lên thành phố lớn.)",
            Some("vocab_18_14"),
            "田舎", "いなか", "ĐIỀN XÁ",
            "Miền quê, vùng nông thôn yên tĩnh, hoặc chỉ quê hương mình.",
            "夏休みに田舎へ帰る。(Kỳ nghỉ hè về quê.)",
            Some("vocab_18_15"),
            "Cặp từ trái nghĩa kinh điển Bài 18. 都市 (とし) thiên về thuật ngữ quy hoạch đô thị.",
        ),
        pair(
            "pair_tsuuyaku_honyaku",
            "通訳 (Tsuuyaku) vs 翻訳 (Honyaku)",
            "Ngôn ngữ & Công việc",
            "通訳", "つうやく", "THÔNG DỊCH",
            "Phiên dịch NÓI trực tiếp trong hội nghị, đàm phán, giao tiếp.",
            "会議で日本語を通訳する。(Phiên dịch tiếng Nhật trong cuộc họp.)",
            None,
            "翻訳", "ほんやく", "PHIÊN DỊCH",
            "Biên dịch VIẾT sách báo, tài liệu, hợp đồng, phụ đề.",
            "日本の小説をベトナム語に翻訳する。(Dịch tiểu thuyết Nhật sang tiếng Việt.)",
            None,
            "通訳 = NÓI (thông ngôn); 翻訳 = VIẾT (dịch sách/văn bản).",
        ),
        pair(
            "pair_senpai_kouhai",
            "先輩 (Senpai) vs 後輩 (Kouhai)",
            "Quan hệ xã hội",
            "先輩", "せんぱい", "TIỀN BỐI",
            "Đàn anh/chị: người vào trường, câu lạc bộ hoặc công ty trước mình.",
            "会社の先輩に相談する。(Trao đổi/hỏi ý kiến đàn anh ở công ty.)",
            None,
            "後輩", "こうはい", "HẬU BỐI",
            "Đàn em: người vào trường, câu lạc bộ hoặc công ty sau mình.",
            "後輩に仕事を教える。(Hướng dẫn công việc cho đàn em.)",
            None,
            "Không tính theo tuổi tác tuyệt đối mà tính theo thâm niên vào tổ chức trước/sau.",
        ),
        pair(
            "pair_kougai_kougai",
            "郊外 (Kougai) vs 公害 (Kougai)",
            "Đồng âm khác nghĩa",
            "郊外", "こうがい", "GIAO NGOẠI",
            "Vùng ngoại ô, ngoại thành yên tĩnh xung quanh thành phố lớn.",
            "郊外の静かな住宅地に引っ越した。(Chuyển đến khu dân cư yên tĩnh ở ngoại ô.)",
            Some("vocab_18_18"),
            "公害", "こうがい", "CÔNG HẠI",
            "Ô nhiễm môi trường công cộng do nhà máy, khói bụi, tiếng ồn gây ra.",
            "工場からの排水による公害が問題になった。(Ô nhiễm do nước thải nhà máy trở thành vấn đề.)",
            Some("vocab_18_41"),
            "Cùng đọc là こうがい (Kougai) ở Bài 18! Nhìn Hán tự để phân biệt Ngoại ô vs Ô nhiễm.",
        ),
        pair(
            "pair_shushou_daitouryou",
            "首相 (Shushou) vs 大統領 (Daitouryou)",
            "Chính trị & Xã hội",
            "首相", "しゅしょう", "THỦ TƯỚNG",
            "Thủ tướng (người đứng đầu chính phủ trong chế độ đại nghị như Nhật Bản, Anh).",
            "日本の首相が国会で演説した。(Thủ tướng Nhật phát biểu tại Quốc hội.)",
            Some("vocab_18_06"),
            "大統領", "だいとうりょう", "ĐẠI THỐNG LÃNH",
            "Tổng thống (người đứng đầu nhà nước trong chế độ tổng thống như Mỹ, Pháp, Hàn).",
            "アメリカの大統領選挙が行われる。(Cuộc bầu cử Tổng thống Mỹ được tổ chức.)",
            Some("vocab_18_53"),
            "Nhật Bản có 首相 (Thủ tướng / 総理大臣), Mỹ/Hàn có 大統領 (Tổng thống).",
        ),
        pair(
            "pair_kokumin_shimin_juumin",
            "国民 (Kokumin) vs 住民 (Juumin)",
            "Chính trị & Xã hội",
            "国民", "こくみん", "QUỐC DÂN",
            "Công dân của một quốc gia nói chung (mang quốc tịch nước đó).",
            "税金を納めるのは国民の義務だ。(Nộp thuế là nghĩa vụ của công dân.)",
            Some("vocab_18_22"),
            "住民", "じゅうみん", "TRÚ DÂN",
            "Cư dân đang sinh sống tại một khu vực hành chính cụ thể (kể cả người nước ngoài).",
            "市役所で住民票を取る。(Lấy phiếu cư trú ở tòa thị chính.)",
            Some("vocab_18_24"),
            "国民 gắn với quốc gia/quốc tịch; 住民 gắn với nơi cư trú (住民票).",
        ),
        pair(
            "pair_kenri_gimu",
            "権利 (Kenri) vs 義務 (Gimu)",
            "Chính trị & Xã hội",
            "権利", "けんり", "QUYỀN LỢI",
            "Quyền lợi, quyền hạn hợp pháp mà cá nhân được hưởng.",
            "教育を受ける権利 (Quyền được hưởng giáo dục)",
            Some("vocab_18_30"),
            "義務", "ぎむ", "NGHĨA VỤ",
            "Nghĩa vụ, bổn phận bắt buộc phải thực hiện.",
            "義務教育・納税の義務 (Giáo dục bắt buộc · Nghĩa vụ nộp thuế)",
            Some("vocab_18_31"),
            "Cặp khái niệm song hành kinh điển trong Bài 18: 権利と義務 (Quyền lợi và nghĩa vụ).",
        ),
        pair(
            "pair_houritsu_kisoku",
            "法律 (Houritsu) vs 規則 (Kisoku)",
            "Chính trị & Xã hội",
            "法律", "ほうりつ", "PHÁP LUẬT",
            "Luật pháp do Quốc hội ban hành, áp dụng toàn quốc và có chế tài hình sự/dân sự.",
            "国民は法律を守らなければならない。(Công dân phải tuân thủ pháp luật.)",
            Some("vocab_18_26"),
            "規則", "きそく", "QUY TẮC",
            "Nội quy, quy tắc trong phạm vi trường học, công ty, giao thông, tập thể.",
            "学校の規則（ルール）を守る。(Tuân thủ nội quy nhà trường.)",
            Some("vocab_18_27"),
            "法律 = Luật quốc gia; 規則 = Nội quy tổ chức/nơi công cộng.",
        ),
        pair(
            "pair_sangyou_kougyou",
            "産業 (Sangyou) vs 工業 (Kougyou)",
            "Xây dựng & Công nghiệp",
            "産業", "さんぎょう", "SẢN NGHIỆP",
            "Toàn bộ các ngành sản xuất kinh tế nói chung (nông, lâm, ngư, công nghiệp, IT, dịch vụ).",
            "IT産業が急速に発展している。(Ngành công nghiệp IT đang phát triển nhanh.)",
            Some("vocab_19_01"),
            "工業", "こうぎょう", "CÔNG NGHIỆP",
            "Riêng ngành công nghiệp chế tạo, sản xuất nhà máy (ô tô, máy móc, hóa chất).",
            "この地域は自動車工業が盛んだ。(Khu vực này phát triển mạnh công nghiệp ô tô.)",
            Some("vocab_19_04"),
            "産業 là tập hợp lớn (bao gồm cả 農業 nông nghiệp, 漁業 ngư nghiệp và 工業 công nghiệp).",
        ),
        pair(
            "pair_akimasu_akemasu",
            "開きます (自動) vs 開けます (他動)",
            "Tự động từ & Tha động từ",
            "開きます (開く)", "あきます", "KHAI (Tự động từ)",
            "Cửa/cổng TỰ mở hoặc ĐANG ở trạng thái mở (đi với trợ từ が).",
            "ドアが開いています。(Cửa đang mở sẵn.)",
            Some("vocab_29_01"),
            "開けます (開ける)", "あけます", "KHAI (Tha động từ)",
            "Ai đó CHỦ ĐỘNG mở cửa/mở hộp ra (đi với trợ từ を).",
            "寒いので窓を開けないでください。(Trời lạnh nên đừng mở cửa sổ.)",
            None,
            "Có âm 'e' ở đuôi (開ける) là Tha động từ (を); 開く (あく) là Tự động từ (が).",
        ),
        pair(
            "pair_shimarimasu_shimemasu",
            "閉まります (自動) vs 閉めます (他動)",
            "Tự động từ & Tha động từ",
            "閉まります (閉まる)", "しまります", "BẾ (Tự động từ)",
            "Cửa tự đóng lại hoặc đang trong trạng thái đóng (が 閉まっている).",
            "電車のドアが閉まります。(Cửa tàu sắp đóng.)",
            Some("vocab_29_02"),
            "閉めます (閉める)", "しめます", "BẾ (Tha động từ)",
            "Ai đó chủ động đóng cửa lại (を 閉める).",
            "寝る前に窓を閉めます。(Đóng cửa sổ trước khi ngủ.)",
            None,
            "Tương tự 開く/開ける: 閉まる (が) = tự đóng; 閉める (を) = người đóng.",
        ),
        pair(
            "pair_tsukimasu_tsukemasu",
            "つきます (自動) vs つけます (他動)",
            "Tự động từ & Tha động từ",
            "つきます", "つきます", "PHÓ (Tự động từ)",
            "Đèn tự sáng, điện bật sẵn (電気がついています).",
            "部屋の電気がついています。(Đèn phòng đang bật.)",
            None,
            "つけます", "つけます", "PHÓ (Tha động từ)",
            "Bật đèn, bật điều hòa lên (電気をつけます).",
            "暗くなったから電気をつけよう。(Trời tối rồi, bật đèn thôi.)",
            None,
            "Nhóm cặp kinh điển Bài 29: tự bật (がつく) vs người bật (をつける).",
        ),
        pair(
            "pair_kiemasu_keshimasu",
            "消えます (自動) vs 消します (他動)",
            "Tự động từ & Tha động từ",
            "消えます", "きえます", "TIÊU (Tự động từ)",
            "Đèn/lửa tự tắt, chữ tự biến mất (が 消える).",
            "停電で電気が消えた。(Vì mất điện nên đèn tắt phụt.)",
            None,
            "消します", "けします", "TIÊU (Tha động từ)",
            "Ai đó tắt đèn, dập lửa, xóa chữ (を 消す).",
            "部屋を出るとき電気を消してください。(Khi ra khỏi phòng hãy tắt đèn.)",
            None,
            "消える (tự tắt/biến mất) ↔ 消す (chủ động tắt/xóa).",
        ),
        pair(
            "pair_kowaremasu_kowashimasu",
            "壊れます (自動) vs 壊します (他動)",
            "Tự động từ & Tha động từ",
            "壊れます", "こわれます", "HOẠI (Tự động từ)",
            "Đồ vật bị hỏng, bị vỡ (trạng thái hoặc sự cố ngoài ý muốn: が 壊れる).",
            "パソコンが壊れてしまいました。(Máy tính hỏng mất rồi.)",
            None,
            "壊します", "こわします", "HOẠI (Tha động từ)",
            "Ai đó làm hỏng, phá vỡ đồ vật (を 壊す).",
            "子どもがおもちゃを壊した。(Đứa trẻ làm hỏng đồ chơi.)",
            None,
            "Dùng 壊れています khi mô tả đồ vật hiện đang hỏng (Bài 29).",
        ),
        pair(
            "pair_harimasu_kakemasu_kazarimasu",
            "貼ります vs 掛けます vs 飾ります",
            "Hành động & Trạng thái (Bài 30)",
            "貼ります (貼る)", "はります", "THIẾP",
            "Dán phẳng lên bề mặt bằng băng dính, keo (dán tem, dán lịch, dán poster).",
            "壁にカレンダーが貼ってあります。(Trên tường có dán lịch.)",
            Some("vocab_30_02"),
            "掛けます / 飾ります", "かけます / かざります", "QUẢI / SỨC",
            "掛けます = treo lên móc/đinh (tranh, đồng hồ); 飾ります = bày trí, trang trí (hoa, búp bê).",
            "壁に絵が掛けてある・玄関に花を飾る。(Treo tranh trên tường · Cắm hoa trang trí lối vào.)",
            Some("vocab_30_03"),
            "Nhớ bộ 3 Bài 30 với mẫu V-てあります: Dán phẳng (貼る), Treo móc (掛ける), Trang trí đẹp (飾る).",
        ),
        pair(
            "pair_yotei_yoyaku",
            "予定 (Yotei) vs 予約 (Yoyaku)",
            "Kế hoạch & Đời sống",
            "予定", "よてい", "DỰ ĐỊNH",
            "Kế hoạch, lịch trình dự kiến của cá nhân hoặc tổ chức.",
            "来週東京へ行く予定です。(Tôi dự định tuần sau đi Tokyo.)",
            Some("vocab_30_05"),
            "予約", "よやく", "DỰ ƯỚC",
            "Đặt chỗ trước với bên cung cấp dịch vụ (nhà hàng, khách sạn, vé tàu, khám bệnh).",
            "ホテルを予約しました。(Tôi đã đặt phòng khách sạn.)",
            None,
            "予定 = dự định tự lên kế hoạch; 予約 = đặt chỗ/hẹn trước có xác nhận.",
        ),
        pair(
            "pair_yushutsu_yunyuu",
            "輸出 (Yushutsu) vs 輸入 (Yunyuu)",
            "Kinh tế & Thương mại",
            "輸出", "ゆしゅつ", "DU XUẤT",
            "Xuất khẩu hàng hóa ra nước ngoài (出 = đi ra).",
            "日本は自動車を世界中に輸出している。(Nhật xuất khẩu ô tô ra toàn thế giới.)",
            None,
            "輸入", "ゆにゅう", "DU NHẬP",
            "Nhập khẩu hàng hóa từ nước ngoài vào (入 = đi vào).",
            "石油を海外から輸入する。(Nhập khẩu dầu mỏ từ nước ngoài.)",
            None,
            "Nhìn chữ thứ 2: 出 (xuất ra) vs 入 (nhập vào).",
        ),
        pair(
            "pair_genin_riyuu",
            "原因 (Gen'in) vs 理由 (Riyuu)",
            "Logic & Diễn đạt",
            "原因", "げんいん", "NGUYÊN NHÂN",
            "Nguyên nhân khách quan dẫn đến sự việc (thường dùng cho sự cố, tai nạn, vấn đề tiêu cực).",
            "事故の原因を調べる。(Điều tra nguyên nhân vụ tai nạn.)",
            None,
            "理由", "りゆう", "LÝ DO",
            "Lý do, nguyên cớ có tính chủ quan hoặc giải thích động cơ hành động.",
            "遅刻した理由を説明する。(Giải thích lý do đi muộn.)",
            None,
            "Sự cố/tai nạn/bệnh tật -> 原因; giải thích tại sao làm gì -> 理由.",
        ),
        pair(
            "pair_keiken_taiken",
            "経験 (Keiken) vs 体験 (Taiken)",
            "Đời sống & Công việc",
            "経験", "けいけん", "KINH NGHIỆM",
            "Kinh nghiệm tích lũy theo thời gian qua công việc, học tập, cuộc sống.",
            "アルバイトの経験があります。(Tôi có kinh nghiệm làm thêm.)",
            None,
            "体験", "たいけん", "THỂ NGHIỆM",
            "Trải nghiệm trực tiếp bằng bản thân trong một dịp/sự kiện cụ thể.",
            "日本で地震を体験した。(Tôi đã trực tiếp trải nghiệm động đất ở Nhật.)",
            None,
            "Kỹ năng/thâm niên nghề nghiệp = 経験; trải nghiệm thực tế 1 lần = 体験.",
        ),
        pair(
            "pair_seisan_seizou",
            "生産 (Seisan) vs 製造 (Seizou)",
            "Xây dựng & Công nghiệp",
            "生産", "せいさん", "SINH SẢN",
            "Sản xuất nói chung (bao gồm cả nông nghiệp, chăn nuôi, công nghiệp, nội dung).",
            "米の生産量が増えた。(Sản lượng gạo tăng lên.)",
            Some("vocab_19_07"),
            "製造", "せいぞう", "CHẾ TẠO",
            "Chế tạo, gia công sản phẩm công nghiệp hoặc thực phẩm chế biến từ nguyên liệu.",
            "この工場で自動車を製造している。(Nhà máy này chế tạo ô tô.)",
            None,
            "Nông sản/tổng thể = 生産; chế tạo/sản xuất trong nhà máy = 製造.",
        ),
        pair(
            "pair_sansei_hantai",
            "賛成 (Sansei) vs 反対 (Hantai)",
            "Thảo luận & Ý kiến",
            "賛成", "さんせい", "TÁN THÀNH",
            "Đồng ý, tán thành với ý kiến hoặc đề xuất.",
            "あなたの意見に賛成です。(Tôi tán thành ý kiến của bạn.)",
            None,
            "反対", "はんたい", "PHẢN ĐỐI",
            "Phản đối ý kiến, hoặc chỉ hướng/ý nghĩa ngược lại (trái nghĩa).",
            "その計画には反対します。(Tôi phản đối kế hoạch đó.)",
            None,
            "Cả 2 đều đi với trợ từ に (〜に賛成する / 〜に反対する).",
        ),
        pair(
            "pair_zouka_genshou",
            "増加 (Zouka) vs 減少 (Genshou)",
            "Số liệu & Thống kê",
            "増加", "ぞうか", "TĂNG GIA",
            "Tăng lên về số lượng, tỷ lệ (trang trọng, hay dùng trong báo cáo/tin tức).",
            "外国人観光客が増加している。(Khách du lịch nước ngoài đang gia tăng.)",
            None,
            "減少", "げんしょう", "GIẢM THIỂU",
            "Giảm xuống về số lượng, tỷ lệ.",
            "農村の人口が減少している。(Dân số nông thôn đang giảm sút.)",
            None,
            "Văn nói dùng 増える/減る; văn viết/báo chí N3 dùng 増加する/減少する.",
        ),
    ]
}

#[allow(clippy::too_many_arguments)]
fn pair(
    id: &str,
    title: &str,
    category: &str,
    wa_k: &str,
    wa_r: &str,
    wa_hv: &str,
    wa_sum: &str,
    wa_ex: &str,
    wa_vid: Option<&str>,
    wb_k: &str,
    wb_r: &str,
    wb_hv: &str,
    wb_sum: &str,
    wb_ex: &str,
    wb_vid: Option<&str>,
    tip: &str,
) -> ConfusablePair {
    ConfusablePair {
        id: id.to_string(),
        title: title.to_string(),
        category: category.to_string(),
        word_a_kanji: wa_k.to_string(),
        word_a_reading: wa_r.to_string(),
        word_a_hanviet: wa_hv.to_string(),
        word_a_summary: wa_sum.to_string(),
        word_a_example: wa_ex.to_string(),
        word_a_vocab_id: wa_vid.map(|s| s.to_string()),
        word_b_kanji: wb_k.to_string(),
        word_b_reading: wb_r.to_string(),
        word_b_hanviet: wb_hv.to_string(),
        word_b_summary: wb_sum.to_string(),
        word_b_example: wb_ex.to_string(),
        word_b_vocab_id: wb_vid.map(|s| s.to_string()),
        tip: tip.to_string(),
    }
}

/// 100% Offline contextual lookup & comparison assistant (replaces legacy "AI Assistant").
pub fn answer_offline_query(
    query: &str,
    pairs: &[ConfusablePair],
    all_vocabs: &[VocabEntry],
) -> AssistantReply {
    let q = query.trim();
    if q.is_empty() {
        return AssistantReply {
            answer: "Nhập câu hỏi tra cứu nhanh: ví dụ \"Phân biệt 教師 và 先生\", \"Bài 18 có từ gì?\", hoặc \"Từ 選挙 nghĩa là gì?\"".to_string(),
            matched_vocab_ids: vec![],
            matched_pair_ids: vec![],
        };
    }

    let q_norm = strip_vietnamese_diacritics(q);
    let q_romaji = normalize_romaji(&q_norm);

    // 1. Check confusable pairs (if query mentions both sides OR asks to compare one side)
    let mut matched_pairs: Vec<&ConfusablePair> = Vec::new();
    for p in pairs {
        let a_hit = q.contains(&p.word_a_kanji)
            || q.contains(&p.word_a_reading)
            || (!p.word_a_reading.is_empty()
                && q_romaji.contains(&normalize_romaji(&p.word_a_reading)));
        let b_hit = q.contains(&p.word_b_kanji)
            || q.contains(&p.word_b_reading)
            || (!p.word_b_reading.is_empty()
                && q_romaji.contains(&normalize_romaji(&p.word_b_reading)));

        if (a_hit && b_hit)
            || ((a_hit || b_hit)
                && (q_norm.contains("phan biet")
                    || q_norm.contains("khac nhau")
                    || q_norm.contains("vs")))
        {
            matched_pairs.push(p);
        }
    }
    if let Some(p) = matched_pairs.first() {
        let mut vids = Vec::new();
        if let Some(id) = &p.word_a_vocab_id {
            vids.push(id.clone());
        }
        if let Some(id) = &p.word_b_vocab_id {
            vids.push(id.clone());
        }
        let ans = format!(
            "PHÂN BIỆT: {}\n[Chủ đề: {}]\n\n1. {} ({}) · [{}]\n   • {}\n   • Ví dụ: {}\n\n2. {} ({}) · [{}]\n   • {}\n   • Ví dụ: {}\n\nMẹo nhớ: {}",
            p.title, p.category,
            p.word_a_kanji, p.word_a_reading, p.word_a_hanviet, p.word_a_summary, p.word_a_example,
            p.word_b_kanji, p.word_b_reading, p.word_b_hanviet, p.word_b_summary, p.word_b_example,
            p.tip
        );
        return AssistantReply {
            answer: ans,
            matched_vocab_ids: vids,
            matched_pair_ids: matched_pairs.iter().map(|x| x.id.clone()).collect(),
        };
    }

    // 2. Lesson query: "bài 19"
    if let Some(lesson_num) = extract_lesson_number(&q_norm) {
        let words: Vec<&VocabEntry> = all_vocabs
            .iter()
            .filter(|v| v.lesson == lesson_num)
            .collect();
        if !words.is_empty() {
            let mut lines = vec![format!(
                "DANH SÁCH BÀI {}: {} ({} từ)",
                lesson_num,
                words[0].lesson_title,
                words.len()
            )];
            for (idx, w) in words.iter().take(25).enumerate() {
                let hv = if w.hanviet.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", w.hanviet)
                };
                lines.push(format!(
                    "{}. {} ({}){} -> {}",
                    idx + 1,
                    w.kanji,
                    w.hiragana,
                    hv,
                    w.meaning
                ));
            }
            if words.len() > 25 {
                lines.push(format!(
                    "... và còn {} từ nữa trong mục Khóa học.",
                    words.len() - 25
                ));
            }
            return AssistantReply {
                answer: lines.join("\n"),
                matched_vocab_ids: words.iter().take(10).map(|w| w.id.clone()).collect(),
                matched_pair_ids: vec![],
            };
        }
    }

    // 3. Best matching vocabulary word
    let mut best_score = 0i32;
    let mut best: Option<&VocabEntry> = None;
    for w in all_vocabs {
        let mut score = 0i32;
        if !w.kanji.is_empty() && q.contains(&w.kanji) {
            score = 100 + (w.kanji.chars().count() as i32) * 5;
        } else if !w.hiragana.is_empty() && q.contains(&w.hiragana) {
            score = 80 + (w.hiragana.chars().count() as i32) * 3;
        } else {
            for r_part in w.romaji.split(['/', ',']) {
                let rn = normalize_romaji(r_part.trim());
                if rn.len() >= 3 && q_romaji.contains(&rn) {
                    score = score.max(60 + (rn.len() as i32) * 2);
                }
            }
        }
        if score == 0 {
            let m_norm = strip_vietnamese_diacritics(&w.meaning);
            for part in m_norm.split([',', ';', '/', '(', ')']) {
                let pt = part.trim();
                if pt.len() >= 4 && q_norm.contains(pt) {
                    score = score.max(40 + pt.len() as i32);
                }
            }
        }
        if score > best_score {
            best_score = score;
            best = Some(w);
        }
    }

    if let Some(w) = best {
        let mut ans = format!(
            "TÌM THẤY TỪ VỰNG:\n• Bài {}: {}\n• Kanji: {} ({})\n• Romaji: {}\n• Hán Việt: {}\n• Nghĩa: {}",
            w.lesson, w.lesson_title, w.kanji, w.hiragana, w.romaji, w.hanviet, w.meaning
        );
        if !w.example_jp.is_empty() {
            ans.push_str(&format!(
                "\n\nVí dụ:\n  {}\n  {}",
                w.example_jp, w.example_vi
            ));
        }
        if !w.note.is_empty() {
            ans.push_str(&format!("\n\nLưu ý ngữ cảnh: {}", w.note));
        }
        return AssistantReply {
            answer: ans,
            matched_vocab_ids: vec![w.id.clone()],
            matched_pair_ids: vec![],
        };
    }

    AssistantReply {
        answer: "Chưa tìm thấy kết quả khớp trực tiếp. Hãy thử:\n• \"Phân biệt 教師 và 先生\"\n• \"Phân biệt 建設 và 建築\"\n• \"Bài 19 có từ gì?\"\n• \"Từ 選挙 nghĩa là gì?\"".to_string(),
        matched_vocab_ids: vec![],
        matched_pair_ids: vec![],
    }
}

fn extract_lesson_number(q_norm: &str) -> Option<i32> {
    let idx = q_norm.find("bai")?;
    let rest = q_norm[idx + 3..].trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<i32>().ok()
}
