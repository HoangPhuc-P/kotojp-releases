/// Live Romaji → Hiragana IME converter (Hepburn + Kunrei) used by both
/// Latin dictionary search and Active Recall Typing Mode.
pub fn romaji_to_hiragana(input: &str) -> String {
    let lower = crate::japanese::strip_vietnamese_diacritics(input);
    let chars: Vec<char> = lower.chars().collect();
    let len = chars.len();
    let mut out = String::with_capacity(len * 3);
    let mut i = 0;

    while i < len {
        let c = chars[i];
        if c == '-' {
            out.push('ー');
            i += 1;
            continue;
        }
        if !c.is_ascii_alphabetic() && c != '\'' {
            out.push(c);
            i += 1;
            continue;
        }
        if c == '\'' {
            i += 1;
            continue;
        }

        // Special handling for `n` (ん)
        if c == 'n' {
            if i + 1 < len {
                let next = chars[i + 1];
                if next == '\'' {
                    out.push('ん');
                    i += 2;
                    continue;
                }
                if next == 'n' {
                    // For `nn` + vowel/y (e.g. `konnichiwa`), emit `ん` and leave the 2nd `n` for `ni`.
                    let keep_second =
                        i + 2 < len && (is_vowel(chars[i + 2]) || chars[i + 2] == 'y');
                    out.push('ん');
                    i += if keep_second { 1 } else { 2 };
                    continue;
                }
                if !is_vowel(next) && next != 'y' {
                    out.push('ん');
                    i += 1;
                    continue;
                }
            } else {
                // Trailing single `n` stays `n` for live IME? For search/submit we treat it gently.
                out.push('ん');
                i += 1;
                continue;
            }
        }

        // Double consonant -> っ (except n, vowels)
        if i + 1 < len && chars[i + 1] == c && is_geminate_consonant(c) {
            out.push('っ');
            i += 1;
            continue;
        }
        // `tch` -> っち...
        if i + 2 < len && c == 't' && chars[i + 1] == 'c' && chars[i + 2] == 'h' {
            out.push('っ');
            i += 1;
            continue;
        }

        // Try 3-char, 2-char, then 1-char syllable matches
        if i + 3 <= len {
            let s3: String = chars[i..i + 3].iter().collect();
            if let Some(kana) = match_romaji_3(&s3) {
                out.push_str(kana);
                i += 3;
                continue;
            }
        }
        if i + 2 <= len {
            let s2: String = chars[i..i + 2].iter().collect();
            if let Some(kana) = match_romaji_2(&s2) {
                out.push_str(kana);
                i += 2;
                continue;
            }
        }
        if let Some(kana) = match_vowel(c) {
            out.push(kana);
            i += 1;
            continue;
        }

        // Keep unmatched Latin char as-is (e.g. while user is mid-keystroke typing "k")
        out.push(c);
        i += 1;
    }

    out
}

/// Returns true if the query consists predominantly of ASCII Latin letters.
pub fn is_latin_query(input: &str) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut alpha = 0usize;
    let mut jp = 0usize;
    for ch in trimmed.chars() {
        if crate::japanese::is_kana_char(ch) || crate::japanese::is_kanji_char(ch) {
            jp += 1;
        } else if ch.is_ascii_alphabetic() {
            alpha += 1;
        }
    }
    alpha > 0 && jp == 0
}

#[inline]
fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'i' | 'u' | 'e' | 'o')
}

#[inline]
fn is_geminate_consonant(c: char) -> bool {
    matches!(
        c,
        'k' | 's' | 't' | 'p' | 'g' | 'z' | 'd' | 'b' | 'c' | 'f' | 'h' | 'j' | 'm' | 'r' | 'w'
    )
}

fn match_vowel(c: char) -> Option<char> {
    match c {
        'a' => Some('あ'),
        'i' => Some('い'),
        'u' => Some('う'),
        'e' => Some('え'),
        'o' => Some('お'),
        _ => None,
    }
}

fn match_romaji_2(s: &str) -> Option<&'static str> {
    Some(match s {
        "ka" => "か",
        "ki" => "き",
        "ku" => "く",
        "ke" => "け",
        "ko" => "こ",
        "sa" => "さ",
        "si" => "し",
        "su" => "す",
        "se" => "せ",
        "so" => "そ",
        "ta" => "た",
        "ti" => "ち",
        "tu" => "つ",
        "te" => "て",
        "to" => "と",
        "na" => "な",
        "ni" => "に",
        "nu" => "ぬ",
        "ne" => "ね",
        "no" => "の",
        "ha" => "は",
        "hi" => "ひ",
        "hu" => "ふ",
        "he" => "へ",
        "ho" => "ほ",
        "fu" => "ふ",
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
        "la" => "ら",
        "li" => "り",
        "lu" => "る",
        "le" => "れ",
        "lo" => "ろ",
        "wa" => "わ",
        "wi" => "うぃ",
        "we" => "うぇ",
        "wo" => "を",
        "ga" => "が",
        "gi" => "ぎ",
        "gu" => "ぐ",
        "ge" => "げ",
        "go" => "ご",
        "za" => "ざ",
        "zi" => "じ",
        "zu" => "ず",
        "ze" => "ぜ",
        "zo" => "ぞ",
        "ja" => "じゃ",
        "ji" => "じ",
        "ju" => "じゅ",
        "je" => "じぇ",
        "jo" => "じょ",
        "da" => "だ",
        "di" => "ぢ",
        "du" => "づ",
        "de" => "で",
        "do" => "ど",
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
        "fa" => "ふぁ",
        "fi" => "ふぃ",
        "fe" => "ふぇ",
        "fo" => "ふぉ",
        "va" => "ゔぁ",
        "vi" => "ゔぃ",
        "vu" => "ゔ",
        "ve" => "ゔぇ",
        "vo" => "ゔぉ",
        "xa" => "ぁ",
        "xi" => "ぃ",
        "xu" => "ぅ",
        "xe" => "ぇ",
        "xo" => "ぉ",
        "ca" => "か",
        "cu" => "く",
        "co" => "こ",
        _ => return None,
    })
}

fn match_romaji_3(s: &str) -> Option<&'static str> {
    Some(match s {
        "kya" => "きゃ",
        "kyu" => "きゅ",
        "kyo" => "きょ",
        "sha" | "sya" => "しゃ",
        "shi" => "し",
        "shu" | "syu" => "しゅ",
        "she" | "sye" => "しぇ",
        "sho" | "syo" => "しょ",
        "cha" | "tya" => "ちゃ",
        "chi" => "ち",
        "chu" | "tyu" => "ちゅ",
        "che" | "tye" => "ちぇ",
        "cho" | "tyo" => "ちょ",
        "nya" => "にゃ",
        "nyu" => "にゅ",
        "nyo" => "にょ",
        "hya" => "ひゃ",
        "hyu" => "ひゅ",
        "hyo" => "ひょ",
        "mya" => "みゃ",
        "myu" => "みゅ",
        "myo" => "みょ",
        "rya" => "りゃ",
        "ryu" => "りゅ",
        "ryo" => "りょ",
        "gya" => "ぎゃ",
        "gyu" => "ぎゅ",
        "gyo" => "ぎょ",
        "jya" | "zya" => "じゃ",
        "jyu" | "zyu" => "じゅ",
        "jyo" | "zyo" => "じょ",
        "dya" => "ぢゃ",
        "dyu" => "ぢゅ",
        "dyo" => "ぢょ",
        "bya" => "びゃ",
        "byu" => "びゅ",
        "byo" => "びょ",
        "pya" => "ぴゃ",
        "pyu" => "ぴゅ",
        "pyo" => "ぴょ",
        "tsu" => "つ",
        "thi" => "てぃ",
        "dhi" => "でぃ",
        "xya" => "ゃ",
        "xyu" => "ゅ",
        "xyo" => "ょ",
        "xtu" | "ltu" => "っ",
        _ => return None,
    })
}
