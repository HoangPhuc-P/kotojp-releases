use crate::models::{ConjugationItem, PitchMora, RubySegment};

/// Strip Vietnamese diacritics and lowercase for accent-insensitive search.
pub fn strip_vietnamese_diacritics(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'á' | 'à' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ấ' | 'ầ'
            | 'ẩ' | 'ẫ' | 'ậ' | 'Á' | 'À' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ắ' | 'Ằ' | 'Ẳ' | 'Ẵ' | 'Ặ'
            | 'Â' | 'Ấ' | 'Ầ' | 'Ẩ' | 'Ẫ' | 'Ậ' => 'a',
            'đ' | 'Đ' => 'd',
            'é' | 'è' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' | 'É' | 'È' | 'Ẻ'
            | 'Ẽ' | 'Ẹ' | 'Ê' | 'Ế' | 'Ề' | 'Ể' | 'Ễ' | 'Ệ' => 'e',
            'í' | 'ì' | 'ỉ' | 'ĩ' | 'ị' | 'Í' | 'Ì' | 'Ỉ' | 'Ĩ' | 'Ị' => 'i',
            'ó' | 'ò' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ớ' | 'ờ'
            | 'ở' | 'ỡ' | 'ợ' | 'Ó' | 'Ò' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ố' | 'Ồ' | 'Ổ' | 'Ỗ' | 'Ộ'
            | 'Ơ' | 'Ớ' | 'Ờ' | 'Ở' | 'Ỡ' | 'Ợ' => 'o',
            'ú' | 'ù' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' | 'Ú' | 'Ù' | 'Ủ'
            | 'Ũ' | 'Ụ' | 'Ư' | 'Ứ' | 'Ừ' | 'Ử' | 'Ữ' | 'Ự' => 'u',
            'ý' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ' | 'Ý' | 'Ỳ' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'y',
            _ => ch.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    out
}

/// Normalize Romaji for forgiving search (`ou`/`oo`/`ō` -> `o`, `uu`/`ū` -> `u`, remove spaces/punct).
pub fn normalize_romaji(input: &str) -> String {
    let lower = strip_vietnamese_diacritics(input)
        .replace('ō', "o")
        .replace('ū', "u")
        .replace('ā', "a")
        .replace('ē', "e")
        .replace('ī', "i");

    let mut clean = String::with_capacity(lower.len());
    for c in lower.chars() {
        if c.is_ascii_alphanumeric() {
            clean.push(c);
        }
    }
    clean
        .replace("ou", "o")
        .replace("oo", "o")
        .replace("uu", "u")
        .replace("wo", "o")
}

/// Convert Romaji text to Hiragana (or Katakana if `katakana == true`).
/// Supports standard Hepburn + Nihon-shiki inputs (`sha`/`sya`, `chi`/`ti`, `tsu`/`tu`,
/// `nn`/`n'`, double consonant `kk` -> `っk`, `-` -> `ー`).
pub fn romaji_to_kana(input: &str, katakana: bool) -> String {
    let lower = input.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut hira = String::with_capacity(chars.len() * 2);
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if !c.is_ascii_alphabetic() {
            if c == '-' {
                hira.push('ー');
            } else if c != '\'' {
                hira.push(c);
            }
            i += 1;
            continue;
        }

        // Handle explicit n' or nn -> ん
        if c == 'n' {
            if i + 1 < chars.len() && chars[i + 1] == '\'' {
                hira.push('ん');
                i += 2;
                continue;
            }
            if i + 1 < chars.len() && chars[i + 1] == 'n' {
                // Only consume 'nn' as ん + next if not followed by vowel? Actually standard IME: 'nn' -> 'ん'
                hira.push('ん');
                i += 2;
                continue;
            }
            if i + 1 >= chars.len() || (!is_vowel(chars[i + 1]) && chars[i + 1] != 'y') {
                hira.push('ん');
                i += 1;
                continue;
            }
        }

        // Double consonant -> っ (except 'n', handled above)
        if i + 1 < chars.len() && chars[i] == chars[i + 1] && !is_vowel(c) && c != 'n' {
            hira.push('っ');
            i += 1;
            continue;
        }
        // 'tch' / 'cch' -> っ + ch
        if i + 2 < chars.len() && c == 't' && chars[i + 1] == 'c' && chars[i + 2] == 'h' {
            hira.push('っ');
            i += 1;
            continue;
        }

        // Try 4-char, 3-char, 2-char, 1-char matches
        let mut matched = false;
        for len in [4usize, 3, 2, 1] {
            if i + len <= chars.len() {
                let slice: String = chars[i..i + len].iter().collect();
                if let Some(kana) = lookup_romaji_token(&slice) {
                    hira.push_str(kana);
                    i += len;
                    matched = true;
                    break;
                }
            }
        }
        if !matched {
            hira.push(c);
            i += 1;
        }
    }

    if katakana {
        hiragana_to_katakana(&hira)
    } else {
        hira
    }
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'i' | 'u' | 'e' | 'o')
}

pub fn hiragana_to_katakana(s: &str) -> String {
    s.chars()
        .map(|c| {
            let u = c as u32;
            if (0x3041..=0x3096).contains(&u) {
                char::from_u32(u + 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

pub fn katakana_to_hiragana(s: &str) -> String {
    s.chars()
        .map(|c| {
            let u = c as u32;
            if (0x30A1..=0x30F6).contains(&u) {
                char::from_u32(u - 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

fn lookup_romaji_token(tok: &str) -> Option<&'static str> {
    Some(match tok {
        // 4-char
        "ltsu" | "xtsu" => "っ",
        // 3-char digraphs
        "kya" => "きゃ",
        "kyu" => "きゅ",
        "kyo" => "きょ",
        "gya" => "ぎゃ",
        "gyu" => "ぎゅ",
        "gyo" => "ぎょ",
        "sha" | "sya" => "しゃ",
        "shu" | "syu" => "しゅ",
        "sho" | "syo" => "しょ",
        "she" | "sye" => "しぇ",
        "ja" | "jya" | "zya" => "じゃ",
        "ju" | "jyu" | "zyu" => "じゅ",
        "jo" | "jyo" | "zyo" => "じょ",
        "je" | "jye" => "じぇ",
        "cha" | "tya" | "cya" => "ちゃ",
        "chu" | "tyu" | "cyu" => "ちゅ",
        "cho" | "tyo" | "cyo" => "ちょ",
        "che" => "ちぇ",
        "nya" => "にゃ",
        "nyu" => "にゅ",
        "nyo" => "にょ",
        "hya" => "ひゃ",
        "hyu" => "ひゅ",
        "hyo" => "ひょ",
        "bya" => "びゃ",
        "byu" => "びゅ",
        "byo" => "びょ",
        "pya" => "ぴゃ",
        "pyu" => "ぴゅ",
        "pyo" => "ぴょ",
        "mya" => "みゃ",
        "myu" => "みゅ",
        "myo" => "みょ",
        "rya" => "りゃ",
        "ryu" => "りゅ",
        "ryo" => "りょ",
        "tsu" => "つ",
        "chi" => "ち",
        "shi" => "し",
        "fya" => "ふゃ",
        "fyu" => "ふゅ",
        "fyo" => "ふょ",
        "lya" | "xya" => "ゃ",
        "lyu" | "xyu" => "ゅ",
        "lyo" | "xyo" => "ょ",
        "xtu" | "ltu" => "っ",
        // 2-char
        "ka" => "か",
        "ki" => "き",
        "ku" => "く",
        "ke" => "け",
        "ko" => "こ",
        "ga" => "が",
        "gi" => "ぎ",
        "gu" => "ぐ",
        "ge" => "げ",
        "go" => "ご",
        "sa" => "さ",
        "si" => "し",
        "su" => "す",
        "se" => "せ",
        "so" => "そ",
        "za" => "ざ",
        "ji" | "zi" => "じ",
        "zu" => "ず",
        "ze" => "ぜ",
        "zo" => "ぞ",
        "ta" => "た",
        "ti" => "ち",
        "tu" => "つ",
        "te" => "て",
        "to" => "と",
        "da" => "だ",
        "di" => "ぢ",
        "du" => "づ",
        "de" => "で",
        "do" => "ど",
        "na" => "な",
        "ni" => "に",
        "nu" => "ぬ",
        "ne" => "ね",
        "no" => "の",
        "ha" => "は",
        "hi" => "ひ",
        "fu" | "hu" => "ふ",
        "he" => "へ",
        "ho" => "ほ",
        "ba" => "ば",
        "bi" => "び",
        "bu" => "ぶ",
        "be" => "べ",
        "bo" => "ぼ",
        "pa" => "ぱ",
        "pi" => "ぴ",
        "pu" => "ぷ",
        "pe" => "ぺ",
        "po" => "ぽ",
        "ma" => "ま",
        "mi" => "み",
        "mu" => "む",
        "me" => "め",
        "mo" => "も",
        "ya" => "や",
        "yu" => "ゆ",
        "yo" => "よ",
        "ra" => "ら",
        "ri" => "り",
        "ru" => "る",
        "re" => "れ",
        "ro" => "ろ",
        "wa" => "わ",
        "wi" => "うぃ",
        "we" => "うぇ",
        "wo" => "を",
        "fa" => "ふぁ",
        "fi" => "ふぃ",
        "fe" => "ふぇ",
        "fo" => "ふぉ",
        "va" => "ゔぁ",
        "vi" => "ゔぃ",
        "vu" => "ゔ",
        "ve" => "ゔぇ",
        "vo" => "ゔぉ",
        "la" | "xa" => "ぁ",
        "li" | "xi" => "ぃ",
        "lu" | "xu" => "ぅ",
        "le" | "xe" => "ぇ",
        "lo" | "xo" => "ぉ",
        // 1-char vowels
        "a" => "あ",
        "i" => "い",
        "u" => "う",
        "e" => "え",
        "o" => "お",
        _ => return None,
    })
}

fn is_kanji_char(c: char) -> bool {
    let u = c as u32;
    (0x4E00..=0x9FFF).contains(&u) || (0x3400..=0x4DBF).contains(&u) || c == '々'
}

fn is_kana_char(c: char) -> bool {
    let u = c as u32;
    (0x3040..=0x309F).contains(&u) || (0x30A0..=0x30FF).contains(&u)
}

/// Align surface (`kanji` field, e.g. `投票する` or `貼ります`) with `hiragana` (`とうひょうする`, `はります`)
/// into `<ruby>` segments so both Tauri and Android Compose render clean Furigana!
pub fn parse_furigana(surface: &str, reading: &str) -> Vec<RubySegment> {
    let s = surface.trim();
    let r = reading.trim();
    if s.is_empty() {
        return vec![];
    }
    if r.is_empty() || s == r || !s.chars().any(is_kanji_char) {
        return vec![RubySegment {
            base: s.to_string(),
            ruby: None,
        }];
    }
    // If reading contains alternatives like "し・ちょう・そん / し・まち・むら", take primary
    let primary_reading = r.split('/').next().unwrap_or(r).trim();

    let s_chars: Vec<char> = s.chars().collect();
    let r_chars: Vec<char> = primary_reading.chars().collect();

    // Trim matching kana prefix
    let mut prefix = 0usize;
    while prefix < s_chars.len()
        && prefix < r_chars.len()
        && is_kana_char(s_chars[prefix])
        && katakana_to_hiragana(&s_chars[prefix].to_string())
            == katakana_to_hiragana(&r_chars[prefix].to_string())
    {
        prefix += 1;
    }

    // Trim matching kana suffix
    let mut suffix = 0usize;
    while s_chars.len() - suffix > prefix
        && r_chars.len() - suffix > prefix
        && is_kana_char(s_chars[s_chars.len() - 1 - suffix])
        && katakana_to_hiragana(&s_chars[s_chars.len() - 1 - suffix].to_string())
            == katakana_to_hiragana(&r_chars[r_chars.len() - 1 - suffix].to_string())
    {
        suffix += 1;
    }

    let mut segments = Vec::new();
    if prefix > 0 {
        segments.push(RubySegment {
            base: s_chars[..prefix].iter().collect(),
            ruby: None,
        });
    }

    let mid_base: String = s_chars[prefix..s_chars.len() - suffix].iter().collect();
    let mid_ruby: String = r_chars[prefix..r_chars.len() - suffix].iter().collect();
    if !mid_base.is_empty() {
        if mid_base.chars().any(is_kanji_char) && !mid_ruby.is_empty() {
            segments.push(RubySegment {
                base: mid_base,
                ruby: Some(mid_ruby),
            });
        } else {
            segments.push(RubySegment {
                base: mid_base,
                ruby: None,
            });
        }
    }

    if suffix > 0 {
        segments.push(RubySegment {
            base: s_chars[s_chars.len() - suffix..].iter().collect(),
            ruby: None,
        });
    }
    segments
}

/// Split kana reading into Japanese morae (small ゃ/ゅ/ょ/ぁ/ぃ/ぅ/ぇ/ぉ attach to preceding char).
pub fn split_morae(reading: &str) -> Vec<String> {
    let primary = reading.split('/').next().unwrap_or(reading).trim();
    let mut morae: Vec<String> = Vec::new();
    for ch in primary.chars() {
        if matches!(ch, '・' | ' ' | '〔' | '〕' | '(' | ')' | '（' | '）') {
            continue;
        }
        let is_small_yoon = matches!(
            ch,
            'ゃ' | 'ゅ'
                | 'ょ'
                | 'ぁ'
                | 'ぃ'
                | 'ぅ'
                | 'ぇ'
                | 'ぉ'
                | 'ャ'
                | 'ュ'
                | 'ョ'
                | 'ァ'
                | 'ィ'
                | 'ゥ'
                | 'ェ'
                | 'ォ'
        );
        if is_small_yoon {
            if let Some(last) = morae.last_mut() {
                last.push(ch);
                continue;
            }
        }
        morae.push(ch.to_string());
    }
    morae
}

/// Compute mora-by-mora H/L pitch accent curve given a reading and pitch accent number:
/// - `0` (Heiban): L H H H ... (no drop)
/// - `1` (Atamadaka): H L L L ... (drop after mora 1)
/// - `k >= 2` (Nakadaka / Odaka): L H ... H(k) L ... (drop after mora k)
pub fn compute_pitch_accent(reading: &str, pitch_str: &str) -> Vec<PitchMora> {
    let morae = split_morae(reading);
    if morae.is_empty() {
        return vec![];
    }
    let accent_idx: usize = pitch_str
        .split(',')
        .next()
        .and_then(|s| s.trim().parse::<usize>().ok())
        .unwrap_or_else(|| default_pitch_estimate(morae.len()));

    morae
        .into_iter()
        .enumerate()
        .map(|(idx, mora)| {
            let pos = idx + 1;
            let high = if accent_idx == 0 {
                pos >= 2
            } else if accent_idx == 1 {
                pos == 1
            } else {
                pos >= 2 && pos <= accent_idx
            };
            let drop_after = accent_idx > 0 && pos == accent_idx;
            PitchMora {
                mora,
                high,
                drop_after,
            }
        })
        .collect()
}

fn default_pitch_estimate(mora_count: usize) -> usize {
    match mora_count {
        0 | 1 => 1,
        2 => 1,
        3 | 4 => 0,
        _ => mora_count.saturating_sub(2),
    }
}

/// Generate 12+ Japanese conjugations for verbs and adjectives.
pub fn conjugate_word(kanji: &str, hiragana: &str, word_type: &str) -> Vec<ConjugationItem> {
    let wt = word_type.to_lowercase();
    let k = kanji.trim();
    let h = hiragana.split('/').next().unwrap_or(hiragana).trim();

    if wt.contains("động từ") || wt.contains("verb") || k.ends_with("する") || k.ends_with("ます")
    {
        if let Some(items) = conjugate_verb(k, h, &wt) {
            return items;
        }
    }
    if wt.contains("tính từ い")
        || (wt.contains("tính từ") && h.ends_with('い') && !wt.contains("な"))
    {
        return conjugate_i_adj(k, h);
    }
    if wt.contains("tính từ な") || wt.contains("tính từ") {
        return conjugate_na_adj(k, h);
    }
    vec![]
}

fn masu_to_dict_group1(stem_k: &str, stem_h: &str) -> Option<(String, String)> {
    let last_h = stem_h.chars().last()?;
    let dict_end = match last_h {
        'い' => 'う',
        'ち' => 'つ',
        'り' => 'る',
        'み' => 'む',
        'び' => 'ぶ',
        'に' => 'ぬ',
        'き' => 'く',
        'ぎ' => 'ぐ',
        'し' => 'す',
        _ => return None,
    };
    let k_prefix: String = stem_k
        .chars()
        .take(stem_k.chars().count().saturating_sub(1))
        .collect();
    let h_prefix: String = stem_h
        .chars()
        .take(stem_h.chars().count().saturating_sub(1))
        .collect();
    Some((
        format!("{}{}", k_prefix, dict_end),
        format!("{}{}", h_prefix, dict_end),
    ))
}

fn conjugate_verb(kanji: &str, hiragana: &str, wt_lower: &str) -> Option<Vec<ConjugationItem>> {
    // Strip leading subject/object phrases like "法律を守る" or "投票する" -> focus on final verb
    let (k_pre, k_verb) = split_phrase_tail(kanji);
    let (h_pre, h_verb) = split_phrase_tail(hiragana);

    // Determine verb group & dictionary form
    let (group, dict_k, dict_h) = if k_verb.ends_with("する") || h_verb.ends_with("する") {
        (3u8, k_verb.to_string(), h_verb.to_string())
    } else if k_verb.ends_with("します") || h_verb.ends_with("します") {
        (
            3u8,
            replace_suffix(k_verb, "します", "する"),
            replace_suffix(h_verb, "します", "する"),
        )
    } else if k_verb == "来ます"
        || k_verb == "来る"
        || ((h_verb == "きます" || h_verb == "くる") && k_verb.contains('来'))
    {
        (3u8, "来る".to_string(), "くる".to_string())
    } else if k_verb.ends_with("ます") && h_verb.ends_with("ます") {
        let sk = k_verb.strip_suffix("ます")?;
        let sh = h_verb.strip_suffix("ます")?;
        if wt_lower.contains("nhóm 2")
            || (sh.chars().last().map(is_e_row).unwrap_or(false) && !wt_lower.contains("nhóm 1"))
        {
            (2u8, format!("{}る", sk), format!("{}る", sh))
        } else {
            let (dk, dh) = masu_to_dict_group1(sk, sh)?;
            (1u8, dk, dh)
        }
    } else if wt_lower.contains("nhóm 3") {
        (3u8, format!("{}する", k_verb), format!("{}する", h_verb))
    } else if wt_lower.contains("nhóm 2") && k_verb.ends_with('る') {
        (2u8, k_verb.to_string(), h_verb.to_string())
    } else if k_verb.ends_with('う')
        || k_verb.ends_with('つ')
        || k_verb.ends_with('る')
        || k_verb.ends_with('む')
        || k_verb.ends_with('ぶ')
        || k_verb.ends_with('ぬ')
        || k_verb.ends_with('く')
        || k_verb.ends_with('ぐ')
        || k_verb.ends_with('す')
    {
        (1u8, k_verb.to_string(), h_verb.to_string())
    } else {
        return None;
    };

    let build = |name: &str, jp: &str, fk: &str, fh: &str, note: &str| ConjugationItem {
        name: name.to_string(),
        label_jp: jp.to_string(),
        form: format!("{}{}", k_pre, fk),
        reading: format!("{}{}", h_pre, fh),
        note: note.to_string(),
    };

    if group == 3 {
        if dict_k == "来る" {
            return Some(vec![
                build("Từ điển", "辞書形", "来る", "くる", "Thể nguyên mẫu"),
                build(
                    "Lịch sự (ます)",
                    "ます形",
                    "来ます",
                    "きます",
                    "Giao tiếp trang trọng",
                ),
                build(
                    "Thể て",
                    "て形",
                    "来て",
                    "きて",
                    "Nối câu / yêu cầu (〜てください)",
                ),
                build(
                    "Quá khứ (た)",
                    "た形",
                    "来た",
                    "きた",
                    "Hành động đã xảy ra",
                ),
                build("Phủ định (ない)", "ない形", "来ない", "こない", "Không làm"),
                build(
                    "Quá khứ phủ định",
                    "なかった形",
                    "来なかった",
                    "こなかった",
                    "Đã không làm",
                ),
                build("Khả năng", "可能形", "来られる", "こられる", "Có thể đến"),
                build(
                    "Bị động",
                    "受身形",
                    "来られる",
                    "こられる",
                    "Bị ảnh hưởng do ai đó đến",
                ),
                build(
                    "Sai khiến",
                    "使役形",
                    "来させる",
                    "こさせる",
                    "Cho phép / bắt ai đó đến",
                ),
                build("Điều kiện (ば)", "ば形", "来れば", "くれば", "Nếu đến"),
                build("Ý chí", "意向形", "来よう", "こよう", "Hãy cùng / định đến"),
                build(
                    "Mệnh lệnh / Cấm chỉ",
                    "命令・禁止",
                    "来い / 来るな",
                    "こい / くるな",
                    "Ra lệnh / Cấm",
                ),
            ]);
        }
        let stem_k = dict_k.strip_suffix("する").unwrap_or(&dict_k);
        let stem_h = dict_h.strip_suffix("する").unwrap_or(&dict_h);
        return Some(vec![
            build(
                "Từ điển",
                "辞書形",
                &format!("{}する", stem_k),
                &format!("{}する", stem_h),
                "Động từ nhóm 3",
            ),
            build(
                "Lịch sự (ます)",
                "ます形",
                &format!("{}します", stem_k),
                &format!("{}します", stem_h),
                "Giao tiếp lịch sự",
            ),
            build(
                "Thể て",
                "て形",
                &format!("{}して", stem_k),
                &format!("{}して", stem_h),
                "Nối hành động / 〜ている",
            ),
            build(
                "Quá khứ (た)",
                "た形",
                &format!("{}した", stem_k),
                &format!("{}した", stem_h),
                "Đã thực hiện",
            ),
            build(
                "Phủ định (ない)",
                "ない形",
                &format!("{}しない", stem_k),
                &format!("{}しない", stem_h),
                "Không thực hiện",
            ),
            build(
                "Quá khứ phủ định",
                "なかった形",
                &format!("{}しなかった", stem_k),
                &format!("{}しなかった", stem_h),
                "Đã không thực hiện",
            ),
            build(
                "Khả năng",
                "可能形",
                &format!("{}できる", stem_k),
                &format!("{}できる", stem_h),
                "Có thể làm",
            ),
            build(
                "Bị động",
                "受身形",
                &format!("{}される", stem_k),
                &format!("{}される", stem_h),
                "Bị / được làm",
            ),
            build(
                "Sai khiến",
                "使役形",
                &format!("{}させる", stem_k),
                &format!("{}させる", stem_h),
                "Bắt / cho phép làm",
            ),
            build(
                "Điều kiện (ば)",
                "ば形",
                &format!("{}すれば", stem_k),
                &format!("{}すれば", stem_h),
                "Nếu làm",
            ),
            build(
                "Ý chí",
                "意向形",
                &format!("{}しよう", stem_k),
                &format!("{}しよう", stem_h),
                "Cùng nhau / dự định",
            ),
            build(
                "Mệnh lệnh / Cấm chỉ",
                "命令・禁止",
                &format!("{}しろ / {}するな", stem_k, stem_k),
                &format!("{}しろ / {}するな", stem_h, stem_h),
                "Mệnh lệnh / Cấm",
            ),
        ]);
    }

    if group == 2 {
        let stem_k = dict_k.strip_suffix('る').unwrap_or(&dict_k);
        let stem_h = dict_h.strip_suffix('る').unwrap_or(&dict_h);
        return Some(vec![
            build(
                "Từ điển",
                "辞書形",
                &format!("{}る", stem_k),
                &format!("{}る", stem_h),
                "Động từ nhóm 2 (一段)",
            ),
            build(
                "Lịch sự (ます)",
                "ます形",
                &format!("{}ます", stem_k),
                &format!("{}ます", stem_h),
                "Giao tiếp lịch sự",
            ),
            build(
                "Thể て",
                "て形",
                &format!("{}て", stem_k),
                &format!("{}て", stem_h),
                "Nối câu / 〜ている",
            ),
            build(
                "Quá khứ (た)",
                "た形",
                &format!("{}た", stem_k),
                &format!("{}た", stem_h),
                "Quá khứ thông thường",
            ),
            build(
                "Phủ định (ない)",
                "ない形",
                &format!("{}ない", stem_k),
                &format!("{}ない", stem_h),
                "Phủ định thông thường",
            ),
            build(
                "Quá khứ phủ định",
                "なかった形",
                &format!("{}なかった", stem_k),
                &format!("{}なかった", stem_h),
                "Quá khứ phủ định",
            ),
            build(
                "Khả năng",
                "可能形",
                &format!("{}られる", stem_k),
                &format!("{}られる", stem_h),
                "Có thể (văn nói hay dùng 〜れる)",
            ),
            build(
                "Bị động",
                "受身形",
                &format!("{}られる", stem_k),
                &format!("{}られる", stem_h),
                "Bị / được",
            ),
            build(
                "Sai khiến",
                "使役形",
                &format!("{}させる", stem_k),
                &format!("{}させる", stem_h),
                "Khiến / cho phép",
            ),
            build(
                "Điều kiện (ば)",
                "ば形",
                &format!("{}れば", stem_k),
                &format!("{}れば", stem_h),
                "Nếu",
            ),
            build(
                "Ý chí",
                "意向形",
                &format!("{}よう", stem_k),
                &format!("{}よう", stem_h),
                "Hãy / định",
            ),
            build(
                "Mệnh lệnh / Cấm chỉ",
                "命令・禁止",
                &format!("{}ろ / {}るな", stem_k, stem_k),
                &format!("{}ろ / {}るな", stem_h, stem_h),
                "Mệnh lệnh / Cấm",
            ),
        ]);
    }

    // Group 1 (Godan)
    let end_char = dict_h.chars().last()?;
    let stem_k: String = dict_k
        .chars()
        .take(dict_k.chars().count().saturating_sub(1))
        .collect();
    let stem_h: String = dict_h
        .chars()
        .take(dict_h.chars().count().saturating_sub(1))
        .collect();
    let (i_row, a_row, e_row, o_row, te_end, ta_end) = match end_char {
        'う' => ('い', 'わ', 'え', 'お', "って", "った"),
        'つ' => ('ち', 'た', 'て', 'と', "って", "った"),
        'る' => ('り', 'ら', 'れ', 'ろ', "って", "った"),
        'む' => ('み', 'ま', 'め', 'も', "んで", "んだ"),
        'ぶ' => ('び', 'ば', 'べ', 'ぼ', "んで", "んだ"),
        'ぬ' => ('に', 'な', 'ね', 'の', "んで", "んだ"),
        'く' => {
            if dict_h == "いく" || dict_h == "ゆく" {
                ('き', 'か', 'け', 'こ', "って", "った")
            } else {
                ('き', 'か', 'け', 'こ', "いて", "いた")
            }
        }
        'ぐ' => ('ぎ', 'が', 'げ', 'ご', "いで", "いだ"),
        'す' => ('し', 'さ', 'せ', 'そ', "して", "した"),
        _ => return None,
    };

    Some(vec![
        build(
            "Từ điển",
            "辞書形",
            &dict_k,
            &dict_h,
            "Động từ nhóm 1 (五段)",
        ),
        build(
            "Lịch sự (ます)",
            "ます形",
            &format!("{}{}ます", stem_k, i_row),
            &format!("{}{}ます", stem_h, i_row),
            "Giao tiếp lịch sự",
        ),
        build(
            "Thể て",
            "て形",
            &format!("{}{}", stem_k, te_end),
            &format!("{}{}", stem_h, te_end),
            "Nối câu / 〜ている",
        ),
        build(
            "Quá khứ (た)",
            "た形",
            &format!("{}{}", stem_k, ta_end),
            &format!("{}{}", stem_h, ta_end),
            "Quá khứ thông thường",
        ),
        build(
            "Phủ định (ない)",
            "ない形",
            &format!("{}{}ない", stem_k, a_row),
            &format!("{}{}ない", stem_h, a_row),
            "Phủ định",
        ),
        build(
            "Quá khứ phủ định",
            "なかった形",
            &format!("{}{}なかった", stem_k, a_row),
            &format!("{}{}なかった", stem_h, a_row),
            "Quá khứ phủ định",
        ),
        build(
            "Khả năng",
            "可能形",
            &format!("{}{}る", stem_k, e_row),
            &format!("{}{}る", stem_h, e_row),
            "Có thể làm",
        ),
        build(
            "Bị động",
            "受身形",
            &format!("{}{}れる", stem_k, a_row),
            &format!("{}{}れる", stem_h, a_row),
            "Bị / được làm",
        ),
        build(
            "Sai khiến",
            "使役形",
            &format!("{}{}せる", stem_k, a_row),
            &format!("{}{}せる", stem_h, a_row),
            "Bắt / cho phép làm",
        ),
        build(
            "Điều kiện (ば)",
            "ば形",
            &format!("{}{}ば", stem_k, e_row),
            &format!("{}{}ば", stem_h, e_row),
            "Nếu làm",
        ),
        build(
            "Ý chí",
            "意向形",
            &format!("{}{}う", stem_k, o_row),
            &format!("{}{}う", stem_h, o_row),
            "Hãy cùng / định",
        ),
        build(
            "Mệnh lệnh / Cấm chỉ",
            "命令・禁止",
            &format!("{}{} / {}るな", stem_k, e_row, dict_k),
            &format!("{}{} / {}るな", stem_h, e_row, dict_h),
            "Mệnh lệnh / Cấm",
        ),
    ])
}

fn conjugate_i_adj(kanji: &str, hiragana: &str) -> Vec<ConjugationItem> {
    let (k_pre, k_adj) = split_phrase_tail(kanji);
    let (h_pre, h_adj) = split_phrase_tail(hiragana);
    let (sk, sh) = if k_adj == "いい" || h_adj == "いい" {
        ("よ".to_string(), "よ".to_string())
    } else {
        (
            k_adj.strip_suffix('い').unwrap_or(k_adj).to_string(),
            h_adj.strip_suffix('い').unwrap_or(h_adj).to_string(),
        )
    };
    let build = |name: &str, jp: &str, fk: &str, fh: &str, note: &str| ConjugationItem {
        name: name.to_string(),
        label_jp: jp.to_string(),
        form: format!("{}{}", k_pre, fk),
        reading: format!("{}{}", h_pre, fh),
        note: note.to_string(),
    };
    vec![
        build("Hiện tại", "辞書形", k_adj, h_adj, "Tính từ đuôi い"),
        build(
            "Lịch sự",
            "丁寧形",
            &format!("{}です", k_adj),
            &format!("{}です", h_adj),
            "Lịch sự",
        ),
        build(
            "Phủ định",
            "ない形",
            &format!("{}くない", sk),
            &format!("{}くない", sh),
            "Không ...",
        ),
        build(
            "Quá khứ",
            "た形",
            &format!("{}かった", sk),
            &format!("{}かった", sh),
            "Đã từng ...",
        ),
        build(
            "Quá khứ phủ định",
            "なかった形",
            &format!("{}くなかった", sk),
            &format!("{}くなかった", sh),
            "Đã không ...",
        ),
        build(
            "Thể て",
            "て形",
            &format!("{}くて", sk),
            &format!("{}くて", sh),
            "Nối tính từ",
        ),
        build(
            "Phó từ hóa",
            "連用形",
            &format!("{}く", sk),
            &format!("{}く", sh),
            "Đi với động từ (〜くなる)",
        ),
        build(
            "Điều kiện (ば)",
            "ば形",
            &format!("{}ければ", sk),
            &format!("{}ければ", sh),
            "Nếu ...",
        ),
        build(
            "Danh từ hóa (さ)",
            "名詞化",
            &format!("{}さ", sk),
            &format!("{}さ", sh),
            "Mức độ / tính chất",
        ),
    ]
}

fn conjugate_na_adj(kanji: &str, hiragana: &str) -> Vec<ConjugationItem> {
    let k_stem = kanji.trim_end_matches('な');
    let h_stem = hiragana.trim_end_matches('な');
    let build = |name: &str, jp: &str, fk: &str, fh: &str, note: &str| ConjugationItem {
        name: name.to_string(),
        label_jp: jp.to_string(),
        form: fk.to_string(),
        reading: fh.to_string(),
        note: note.to_string(),
    };
    vec![
        build(
            "Bổ nghĩa danh từ",
            "連体形",
            &format!("{}な", k_stem),
            &format!("{}な", h_stem),
            "Trước danh từ",
        ),
        build(
            "Lịch sự",
            "丁寧形",
            &format!("{}です", k_stem),
            &format!("{}です", h_stem),
            "Hiện tại lịch sự",
        ),
        build(
            "Phủ định",
            "否定形",
            &format!("{}ではない / {}じゃない", k_stem, k_stem),
            &format!("{}ではない / {}じゃない", h_stem, h_stem),
            "Không ...",
        ),
        build(
            "Quá khứ",
            "過去形",
            &format!("{}だった / {}でした", k_stem, k_stem),
            &format!("{}だった / {}でした", h_stem, h_stem),
            "Đã từng ...",
        ),
        build(
            "Quá khứ phủ định",
            "過去否定",
            &format!("{}ではなかった", k_stem),
            &format!("{}ではなかった", h_stem),
            "Đã không ...",
        ),
        build(
            "Thể て",
            "て形",
            &format!("{}で", k_stem),
            &format!("{}で", h_stem),
            "Nối câu",
        ),
        build(
            "Phó từ hóa (に)",
            "連用形",
            &format!("{}に", k_stem),
            &format!("{}に", h_stem),
            "Đi với động từ (〜になる)",
        ),
    ]
}

fn split_phrase_tail(s: &str) -> (&str, &str) {
    for sep in ["を", "が", "に", "へ", "で"] {
        if let Some(pos) = s.rfind(sep) {
            let split_idx = pos + sep.len();
            if split_idx < s.len() {
                return (&s[..split_idx], &s[split_idx..]);
            }
        }
    }
    ("", s)
}

fn replace_suffix(s: &str, from: &str, to: &str) -> String {
    if let Some(stripped) = s.strip_suffix(from) {
        format!("{}{}", stripped, to)
    } else {
        s.to_string()
    }
}

fn is_e_row(c: char) -> bool {
    matches!(
        c,
        'え' | 'け' | 'げ' | 'せ' | 'ぜ' | 'て' | 'で' | 'ね' | 'へ' | 'べ' | 'ぺ' | 'め' | 'れ'
    )
}
