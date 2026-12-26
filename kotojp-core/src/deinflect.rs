use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeinflectionCandidate {
    pub base_form: String,
    pub reasons: Vec<String>,
    pub pos_hint: &'static str,
}

struct Rule {
    kana_in: &'static str,
    kana_out: &'static str,
    reason: &'static str,
    pos_hint: &'static str,
}

// Ordered rules applied recursively (BFS) to recover dictionary base forms
// for Ichidan, Godan, Suru, Kuru, and i/na-adjectives.
const RULES: &[Rule] = &[
    // Polite forms
    Rule {
        kana_in: "ませんでした",
        kana_out: "ます",
        reason: "Quá khứ phủ định lịch sự",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ませんでした",
        kana_out: "る",
        reason: "Quá khứ phủ định lịch sự",
        pos_hint: "v1",
    },
    Rule {
        kana_in: "ました",
        kana_out: "ます",
        reason: "Quá khứ lịch sự",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ません",
        kana_out: "ます",
        reason: "Phủ định lịch sự",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ましょう",
        kana_out: "ます",
        reason: "Ý chí lịch sự",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ます",
        kana_out: "る",
        reason: "Lịch sự (nhóm 2)",
        pos_hint: "v1",
    },
    Rule {
        kana_in: "います",
        kana_out: "う",
        reason: "Lịch sự (nhóm 1)",
        pos_hint: "v5u",
    },
    Rule {
        kana_in: "きます",
        kana_out: "く",
        reason: "Lịch sự (nhóm 1)",
        pos_hint: "v5k",
    },
    Rule {
        kana_in: "ぎます",
        kana_out: "ぐ",
        reason: "Lịch sự (nhóm 1)",
        pos_hint: "v5g",
    },
    Rule {
        kana_in: "します",
        kana_out: "す",
        reason: "Lịch sự (nhóm 1)",
        pos_hint: "v5s",
    },
    Rule {
        kana_in: "します",
        kana_out: "する",
        reason: "Lịch sự (する)",
        pos_hint: "vs",
    },
    Rule {
        kana_in: "ちます",
        kana_out: "つ",
        reason: "Lịch sự (nhóm 1)",
        pos_hint: "v5t",
    },
    Rule {
        kana_in: "にます",
        kana_out: "ぬ",
        reason: "Lịch sự (nhóm 1)",
        pos_hint: "v5n",
    },
    Rule {
        kana_in: "びます",
        kana_out: "ぶ",
        reason: "Lịch sự (nhóm 1)",
        pos_hint: "v5b",
    },
    Rule {
        kana_in: "みます",
        kana_out: "む",
        reason: "Lịch sự (nhóm 1)",
        pos_hint: "v5m",
    },
    Rule {
        kana_in: "ります",
        kana_out: "る",
        reason: "Lịch sự (nhóm 1)",
        pos_hint: "v5r",
    },
    Rule {
        kana_in: "きます",
        kana_out: "くる",
        reason: "Lịch sự (来る)",
        pos_hint: "vk",
    },
    Rule {
        kana_in: "来ます",
        kana_out: "来る",
        reason: "Lịch sự (来る)",
        pos_hint: "vk",
    },
    // Progressive / て-form contractions
    Rule {
        kana_in: "ています",
        kana_out: "て",
        reason: "Đang diễn ra (lịch sự)",
        pos_hint: "v",
    },
    Rule {
        kana_in: "でいます",
        kana_out: "で",
        reason: "Đang diễn ra (lịch sự)",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ている",
        kana_out: "て",
        reason: "Đang diễn ra",
        pos_hint: "v",
    },
    Rule {
        kana_in: "でいる",
        kana_out: "で",
        reason: "Đang diễn ra",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ていない",
        kana_out: "て",
        reason: "Phủ định đang diễn ra",
        pos_hint: "v",
    },
    Rule {
        kana_in: "でいない",
        kana_out: "で",
        reason: "Phủ định đang diễn ra",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ていた",
        kana_out: "て",
        reason: "Quá khứ đang diễn ra",
        pos_hint: "v",
    },
    Rule {
        kana_in: "でいた",
        kana_out: "で",
        reason: "Quá khứ đang diễn ra",
        pos_hint: "v",
    },
    Rule {
        kana_in: "てる",
        kana_out: "て",
        reason: "Đang diễn ra (rút gọn)",
        pos_hint: "v",
    },
    Rule {
        kana_in: "でる",
        kana_out: "で",
        reason: "Đang diễn ra (rút gọn)",
        pos_hint: "v",
    },
    Rule {
        kana_in: "てしまう",
        kana_out: "て",
        reason: "Hoàn thành / tiếc nuối",
        pos_hint: "v",
    },
    Rule {
        kana_in: "てしまった",
        kana_out: "て",
        reason: "Đã lỡ / hoàn thành",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ちゃう",
        kana_out: "て",
        reason: "Rút gọn てしまう",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ちゃった",
        kana_out: "て",
        reason: "Rút gọn てしまった",
        pos_hint: "v",
    },
    // Negative & past negative
    Rule {
        kana_in: "なかった",
        kana_out: "ない",
        reason: "Quá khứ phủ định",
        pos_hint: "v",
    },
    Rule {
        kana_in: "なくて",
        kana_out: "ない",
        reason: "Thể て phủ định",
        pos_hint: "v",
    },
    Rule {
        kana_in: "なければ",
        kana_out: "ない",
        reason: "Điều kiện phủ định",
        pos_hint: "v",
    },
    Rule {
        kana_in: "ない",
        kana_out: "る",
        reason: "Phủ định (nhóm 2)",
        pos_hint: "v1",
    },
    Rule {
        kana_in: "わない",
        kana_out: "う",
        reason: "Phủ định (nhóm 1)",
        pos_hint: "v5u",
    },
    Rule {
        kana_in: "かない",
        kana_out: "く",
        reason: "Phủ định (nhóm 1)",
        pos_hint: "v5k",
    },
    Rule {
        kana_in: "がない",
        kana_out: "ぐ",
        reason: "Phủ định (nhóm 1)",
        pos_hint: "v5g",
    },
    Rule {
        kana_in: "さない",
        kana_out: "す",
        reason: "Phủ định (nhóm 1)",
        pos_hint: "v5s",
    },
    Rule {
        kana_in: "たない",
        kana_out: "つ",
        reason: "Phủ định (nhóm 1)",
        pos_hint: "v5t",
    },
    Rule {
        kana_in: "なない",
        kana_out: "ぬ",
        reason: "Phủ định (nhóm 1)",
        pos_hint: "v5n",
    },
    Rule {
        kana_in: "ばない",
        kana_out: "ぶ",
        reason: "Phủ định (nhóm 1)",
        pos_hint: "v5b",
    },
    Rule {
        kana_in: "まない",
        kana_out: "む",
        reason: "Phủ định (nhóm 1)",
        pos_hint: "v5m",
    },
    Rule {
        kana_in: "らない",
        kana_out: "る",
        reason: "Phủ định (nhóm 1)",
        pos_hint: "v5r",
    },
    Rule {
        kana_in: "しない",
        kana_out: "する",
        reason: "Phủ định (する)",
        pos_hint: "vs",
    },
    Rule {
        kana_in: "こない",
        kana_out: "くる",
        reason: "Phủ định (来る)",
        pos_hint: "vk",
    },
    Rule {
        kana_in: "来ない",
        kana_out: "来る",
        reason: "Phủ định (来る)",
        pos_hint: "vk",
    },
    Rule {
        kana_in: "くない",
        kana_out: "い",
        reason: "Phủ định (tính từ い)",
        pos_hint: "adj-i",
    },
    Rule {
        kana_in: "くなかった",
        kana_out: "い",
        reason: "Quá khứ phủ định (tính từ い)",
        pos_hint: "adj-i",
    },
    // Adjective forms
    Rule {
        kana_in: "かった",
        kana_out: "い",
        reason: "Quá khứ (tính từ い)",
        pos_hint: "adj-i",
    },
    Rule {
        kana_in: "くて",
        kana_out: "い",
        reason: "Thể て (tính từ い)",
        pos_hint: "adj-i",
    },
    Rule {
        kana_in: "ければ",
        kana_out: "い",
        reason: "Điều kiện (tính từ い)",
        pos_hint: "adj-i",
    },
    Rule {
        kana_in: "く",
        kana_out: "い",
        reason: "Phó từ (tính từ い)",
        pos_hint: "adj-i",
    },
    Rule {
        kana_in: "さ",
        kana_out: "い",
        reason: "Danh từ hóa (tính từ い)",
        pos_hint: "adj-i",
    },
    // Irregular 行く / いい
    Rule {
        kana_in: "行って",
        kana_out: "行く",
        reason: "Thể て (bất quy tắc)",
        pos_hint: "v5k-s",
    },
    Rule {
        kana_in: "行った",
        kana_out: "行く",
        reason: "Quá khứ (bất quy tắc)",
        pos_hint: "v5k-s",
    },
    Rule {
        kana_in: "いって",
        kana_out: "いく",
        reason: "Thể て (bất quy tắc)",
        pos_hint: "v5k-s",
    },
    Rule {
        kana_in: "いった",
        kana_out: "いく",
        reason: "Quá khứ (bất quy tắc)",
        pos_hint: "v5k-s",
    },
    Rule {
        kana_in: "よかった",
        kana_out: "いい",
        reason: "Quá khứ (bất quy tắc)",
        pos_hint: "adj-i",
    },
    Rule {
        kana_in: "よくない",
        kana_out: "いい",
        reason: "Phủ định (bất quy tắc)",
        pos_hint: "adj-i",
    },
    Rule {
        kana_in: "よくなかった",
        kana_out: "いい",
        reason: "Quá khứ phủ định (bất quy tắc)",
        pos_hint: "adj-i",
    },
    // Past (た / だ)
    Rule {
        kana_in: "した",
        kana_out: "する",
        reason: "Quá khứ (する)",
        pos_hint: "vs",
    },
    Rule {
        kana_in: "した",
        kana_out: "す",
        reason: "Quá khứ (nhóm 1)",
        pos_hint: "v5s",
    },
    Rule {
        kana_in: "きた",
        kana_out: "くる",
        reason: "Quá khứ (来る)",
        pos_hint: "vk",
    },
    Rule {
        kana_in: "来た",
        kana_out: "来る",
        reason: "Quá khứ (来る)",
        pos_hint: "vk",
    },
    Rule {
        kana_in: "った",
        kana_out: "う",
        reason: "Quá khứ (nhóm 1)",
        pos_hint: "v5u",
    },
    Rule {
        kana_in: "った",
        kana_out: "つ",
        reason: "Quá khứ (nhóm 1)",
        pos_hint: "v5t",
    },
    Rule {
        kana_in: "った",
        kana_out: "る",
        reason: "Quá khứ (nhóm 1)",
        pos_hint: "v5r",
    },
    Rule {
        kana_in: "いた",
        kana_out: "く",
        reason: "Quá khứ (nhóm 1)",
        pos_hint: "v5k",
    },
    Rule {
        kana_in: "いだ",
        kana_out: "ぐ",
        reason: "Quá khứ (nhóm 1)",
        pos_hint: "v5g",
    },
    Rule {
        kana_in: "んだ",
        kana_out: "む",
        reason: "Quá khứ (nhóm 1)",
        pos_hint: "v5m",
    },
    Rule {
        kana_in: "んだ",
        kana_out: "ぶ",
        reason: "Quá khứ (nhóm 1)",
        pos_hint: "v5b",
    },
    Rule {
        kana_in: "んだ",
        kana_out: "ぬ",
        reason: "Quá khứ (nhóm 1)",
        pos_hint: "v5n",
    },
    Rule {
        kana_in: "た",
        kana_out: "る",
        reason: "Quá khứ (nhóm 2)",
        pos_hint: "v1",
    },
    // Te-form (て / で)
    Rule {
        kana_in: "して",
        kana_out: "する",
        reason: "Thể て (する)",
        pos_hint: "vs",
    },
    Rule {
        kana_in: "して",
        kana_out: "す",
        reason: "Thể て (nhóm 1)",
        pos_hint: "v5s",
    },
    Rule {
        kana_in: "きて",
        kana_out: "くる",
        reason: "Thể て (来る)",
        pos_hint: "vk",
    },
    Rule {
        kana_in: "来て",
        kana_out: "来る",
        reason: "Thể て (来る)",
        pos_hint: "vk",
    },
    Rule {
        kana_in: "って",
        kana_out: "う",
        reason: "Thể て (nhóm 1)",
        pos_hint: "v5u",
    },
    Rule {
        kana_in: "って",
        kana_out: "つ",
        reason: "Thể て (nhóm 1)",
        pos_hint: "v5t",
    },
    Rule {
        kana_in: "って",
        kana_out: "る",
        reason: "Thể て (nhóm 1)",
        pos_hint: "v5r",
    },
    Rule {
        kana_in: "いて",
        kana_out: "く",
        reason: "Thể て (nhóm 1)",
        pos_hint: "v5k",
    },
    Rule {
        kana_in: "いで",
        kana_out: "ぐ",
        reason: "Thể て (nhóm 1)",
        pos_hint: "v5g",
    },
    Rule {
        kana_in: "んで",
        kana_out: "む",
        reason: "Thể て (nhóm 1)",
        pos_hint: "v5m",
    },
    Rule {
        kana_in: "んで",
        kana_out: "ぶ",
        reason: "Thể て (nhóm 1)",
        pos_hint: "v5b",
    },
    Rule {
        kana_in: "んで",
        kana_out: "ぬ",
        reason: "Thể て (nhóm 1)",
        pos_hint: "v5n",
    },
    Rule {
        kana_in: "て",
        kana_out: "る",
        reason: "Thể て (nhóm 2)",
        pos_hint: "v1",
    },
    // Desiderative (たい)
    Rule {
        kana_in: "たい",
        kana_out: "る",
        reason: "Mong muốn (~たい)",
        pos_hint: "v1",
    },
    Rule {
        kana_in: "いたい",
        kana_out: "う",
        reason: "Mong muốn (~たい)",
        pos_hint: "v5u",
    },
    Rule {
        kana_in: "きたい",
        kana_out: "く",
        reason: "Mong muốn (~たい)",
        pos_hint: "v5k",
    },
    Rule {
        kana_in: "ぎたい",
        kana_out: "ぐ",
        reason: "Mong muốn (~たい)",
        pos_hint: "v5g",
    },
    Rule {
        kana_in: "したい",
        kana_out: "する",
        reason: "Mong muốn (~たい)",
        pos_hint: "vs",
    },
    Rule {
        kana_in: "したい",
        kana_out: "す",
        reason: "Mong muốn (~たい)",
        pos_hint: "v5s",
    },
    Rule {
        kana_in: "ちたい",
        kana_out: "つ",
        reason: "Mong muốn (~たい)",
        pos_hint: "v5t",
    },
    Rule {
        kana_in: "びたい",
        kana_out: "ぶ",
        reason: "Mong muốn (~たい)",
        pos_hint: "v5b",
    },
    Rule {
        kana_in: "みたい",
        kana_out: "む",
        reason: "Mong muốn (~たい)",
        pos_hint: "v5m",
    },
    Rule {
        kana_in: "りたい",
        kana_out: "る",
        reason: "Mong muốn (~たい)",
        pos_hint: "v5r",
    },
    // Passive / Potential / Causative
    Rule {
        kana_in: "させられる",
        kana_out: "る",
        reason: "Sai khiến bị động",
        pos_hint: "v1",
    },
    Rule {
        kana_in: "られる",
        kana_out: "る",
        reason: "Bị động / Khả năng",
        pos_hint: "v1",
    },
    Rule {
        kana_in: "させる",
        kana_out: "る",
        reason: "Sai khiến",
        pos_hint: "v1",
    },
    Rule {
        kana_in: "される",
        kana_out: "する",
        reason: "Bị động (する)",
        pos_hint: "vs",
    },
    Rule {
        kana_in: "させる",
        kana_out: "する",
        reason: "Sai khiến (する)",
        pos_hint: "vs",
    },
    Rule {
        kana_in: "われる",
        kana_out: "う",
        reason: "Bị động (nhóm 1)",
        pos_hint: "v5u",
    },
    Rule {
        kana_in: "かれる",
        kana_out: "く",
        reason: "Bị động (nhóm 1)",
        pos_hint: "v5k",
    },
    Rule {
        kana_in: "がれる",
        kana_out: "ぐ",
        reason: "Bị động (nhóm 1)",
        pos_hint: "v5g",
    },
    Rule {
        kana_in: "される",
        kana_out: "す",
        reason: "Bị động (nhóm 1)",
        pos_hint: "v5s",
    },
    Rule {
        kana_in: "たれる",
        kana_out: "つ",
        reason: "Bị động (nhóm 1)",
        pos_hint: "v5t",
    },
    Rule {
        kana_in: "ばれる",
        kana_out: "ぶ",
        reason: "Bị động (nhóm 1)",
        pos_hint: "v5b",
    },
    Rule {
        kana_in: "まれる",
        kana_out: "む",
        reason: "Bị động (nhóm 1)",
        pos_hint: "v5m",
    },
    Rule {
        kana_in: "られる",
        kana_out: "る",
        reason: "Bị động (nhóm 1)",
        pos_hint: "v5r",
    },
    // Godan potential (e-row + る)
    Rule {
        kana_in: "える",
        kana_out: "う",
        reason: "Khả năng (nhóm 1)",
        pos_hint: "v5u",
    },
    Rule {
        kana_in: "ける",
        kana_out: "く",
        reason: "Khả năng (nhóm 1)",
        pos_hint: "v5k",
    },
    Rule {
        kana_in: "げる",
        kana_out: "ぐ",
        reason: "Khả năng (nhóm 1)",
        pos_hint: "v5g",
    },
    Rule {
        kana_in: "せる",
        kana_out: "す",
        reason: "Khả năng (nhóm 1)",
        pos_hint: "v5s",
    },
    Rule {
        kana_in: "てる",
        kana_out: "つ",
        reason: "Khả năng (nhóm 1)",
        pos_hint: "v5t",
    },
    Rule {
        kana_in: "べる",
        kana_out: "ぶ",
        reason: "Khả năng (nhóm 1)",
        pos_hint: "v5b",
    },
    Rule {
        kana_in: "める",
        kana_out: "む",
        reason: "Khả năng (nhóm 1)",
        pos_hint: "v5m",
    },
    Rule {
        kana_in: "れる",
        kana_out: "る",
        reason: "Khả năng (nhóm 1)",
        pos_hint: "v5r",
    },
    // Conditional (~ば / ~たら)
    Rule {
        kana_in: "たら",
        kana_out: "た",
        reason: "Điều kiện (~たら)",
        pos_hint: "v",
    },
    Rule {
        kana_in: "だら",
        kana_out: "だ",
        reason: "Điều kiện (~たら)",
        pos_hint: "v",
    },
    Rule {
        kana_in: "れば",
        kana_out: "る",
        reason: "Điều kiện (~ば)",
        pos_hint: "v1",
    },
    Rule {
        kana_in: "えば",
        kana_out: "う",
        reason: "Điều kiện (~ば)",
        pos_hint: "v5u",
    },
    Rule {
        kana_in: "けば",
        kana_out: "く",
        reason: "Điều kiện (~ば)",
        pos_hint: "v5k",
    },
    Rule {
        kana_in: "げば",
        kana_out: "ぐ",
        reason: "Điều kiện (~ば)",
        pos_hint: "v5g",
    },
    Rule {
        kana_in: "せば",
        kana_out: "す",
        reason: "Điều kiện (~ば)",
        pos_hint: "v5s",
    },
    Rule {
        kana_in: "てば",
        kana_out: "つ",
        reason: "Điều kiện (~ば)",
        pos_hint: "v5t",
    },
    Rule {
        kana_in: "べば",
        kana_out: "ぶ",
        reason: "Điều kiện (~ば)",
        pos_hint: "v5b",
    },
    Rule {
        kana_in: "めば",
        kana_out: "む",
        reason: "Điều kiện (~ば)",
        pos_hint: "v5m",
    },
    // Volitional (~よう / ~おう)
    Rule {
        kana_in: "よう",
        kana_out: "る",
        reason: "Ý chí (~よう)",
        pos_hint: "v1",
    },
    Rule {
        kana_in: "しよう",
        kana_out: "する",
        reason: "Ý chí (する)",
        pos_hint: "vs",
    },
    Rule {
        kana_in: "こよう",
        kana_out: "くる",
        reason: "Ý chí (来る)",
        pos_hint: "vk",
    },
    Rule {
        kana_in: "おう",
        kana_out: "う",
        reason: "Ý chí (~おう)",
        pos_hint: "v5u",
    },
    Rule {
        kana_in: "こう",
        kana_out: "く",
        reason: "Ý chí (~おう)",
        pos_hint: "v5k",
    },
    Rule {
        kana_in: "ごう",
        kana_out: "ぐ",
        reason: "Ý chí (~おう)",
        pos_hint: "v5g",
    },
    Rule {
        kana_in: "そう",
        kana_out: "す",
        reason: "Ý chí (~おう)",
        pos_hint: "v5s",
    },
    Rule {
        kana_in: "とう",
        kana_out: "つ",
        reason: "Ý chí (~おう)",
        pos_hint: "v5t",
    },
    Rule {
        kana_in: "ぼう",
        kana_out: "ぶ",
        reason: "Ý chí (~おう)",
        pos_hint: "v5b",
    },
    Rule {
        kana_in: "もう",
        kana_out: "む",
        reason: "Ý chí (~おう)",
        pos_hint: "v5m",
    },
    Rule {
        kana_in: "ろう",
        kana_out: "る",
        reason: "Ý chí (~おう)",
        pos_hint: "v5r",
    },
];

/// Recursively deinflect a Japanese word (Kanji/Kana) into possible dictionary base forms.
pub fn deinflect(term: &str) -> Vec<DeinflectionCandidate> {
    let trimmed = term.trim();
    if trimmed.is_empty() || trimmed.chars().count() < 2 {
        return Vec::new();
    }

    let mut results: Vec<DeinflectionCandidate> = Vec::new();
    let mut visited: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<(String, Vec<String>, &'static str, u8)> = VecDeque::new();

    visited.insert(trimmed.to_string());
    queue.push_back((trimmed.to_string(), Vec::new(), "", 0));

    while let Some((cur, reasons, pos_hint, depth)) = queue.pop_front() {
        if depth > 0 {
            results.push(DeinflectionCandidate {
                base_form: cur.clone(),
                reasons: reasons.clone(),
                pos_hint,
            });
        }
        if depth >= 4 || results.len() >= 40 {
            continue;
        }
        for rule in RULES {
            if let Some(stem) = cur.strip_suffix(rule.kana_in) {
                if stem.is_empty()
                    && rule.kana_out != "する"
                    && rule.kana_out != "くる"
                    && rule.kana_out != "来る"
                    && rule.kana_out != "いく"
                    && rule.kana_out != "行く"
                    && rule.kana_out != "いい"
                {
                    continue;
                }
                let next = format!("{stem}{}", rule.kana_out);
                if next.chars().count() < 2 || !visited.insert(next.clone()) {
                    continue;
                }
                let mut next_reasons = Vec::with_capacity(reasons.len() + 1);
                next_reasons.push(rule.reason.to_string());
                next_reasons.extend(reasons.iter().cloned());
                queue.push_back((next, next_reasons, rule.pos_hint, depth + 1));
            }
        }
    }

    results
}
