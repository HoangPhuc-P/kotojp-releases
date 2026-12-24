use crate::models::RubySegment;

/// Strip Vietnamese diacritics (NFC & NFD combining marks), macrons (upper & lower),
/// and lowercase for accent-insensitive search.
pub fn strip_vietnamese_diacritics(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        // Skip Unicode combining diacritical marks (NFD decomposed accents).
        if ('\u{0300}'..='\u{036F}').contains(&ch) {
            continue;
        }
        let mapped = match ch {
            'á' | 'à' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ấ' | 'ầ'
            | 'ẩ' | 'ẫ' | 'ậ' | 'ā' | 'Á' | 'À' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ắ' | 'Ằ' | 'Ẳ' | 'Ẵ'
            | 'Ặ' | 'Â' | 'Ấ' | 'Ầ' | 'Ẩ' | 'Ẫ' | 'Ậ' | 'Ā' => 'a',
            'đ' | 'Đ' => 'd',
            'é' | 'è' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' | 'ē' | 'É' | 'È'
            | 'Ẻ' | 'Ẽ' | 'Ẹ' | 'Ê' | 'Ế' | 'Ề' | 'Ể' | 'Ễ' | 'Ệ' | 'Ē' => 'e',
            'í' | 'ì' | 'ỉ' | 'ĩ' | 'ị' | 'ī' | 'Í' | 'Ì' | 'Ỉ' | 'Ĩ' | 'Ị' | 'Ī' => {
                'i'
            }
            'ó' | 'ò' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ớ' | 'ờ'
            | 'ở' | 'ỡ' | 'ợ' | 'ō' | 'Ó' | 'Ò' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ố' | 'Ồ' | 'Ổ' | 'Ỗ'
            | 'Ộ' | 'Ơ' | 'Ớ' | 'Ờ' | 'Ở' | 'Ỡ' | 'Ợ' | 'Ō' => 'o',
            'ú' | 'ù' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' | 'ū' | 'Ú' | 'Ù'
            | 'Ủ' | 'Ũ' | 'Ụ' | 'Ư' | 'Ứ' | 'Ừ' | 'Ử' | 'Ữ' | 'Ự' | 'Ū' => 'u',
            'ý' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ' | 'Ý' | 'Ỳ' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'y',
            _ => ch.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    out
}

/// Normalize Romaji for forgiving search (`ou`/`oo`/`ō` -> `o`, `uu`/`ū` -> `u`, remove spaces/punct).
pub fn normalize_romaji(input: &str) -> String {
    let lower = strip_vietnamese_diacritics(input);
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

/// Convert Katakana characters to Hiragana while leaving other characters unchanged.
pub fn katakana_to_hiragana(input: &str) -> String {
    input
        .chars()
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

#[inline]
pub fn is_kanji_char(c: char) -> bool {
    let u = c as u32;
    (0x4E00..=0x9FFF).contains(&u) || (0x3400..=0x4DBF).contains(&u) || c == '々'
}

#[inline]
pub fn is_kana_char(c: char) -> bool {
    let u = c as u32;
    (0x3040..=0x309F).contains(&u) || (0x30A0..=0x30FF).contains(&u)
}

#[inline]
fn is_annotation_delim(c: char) -> bool {
    matches!(c, '〔' | '〕' | '（' | '）' | '(' | ')' | '・' | '／' | ' ')
}

/// Align surface (`kanji`, e.g. `投票する`, `食べ物`, `法律〔法〕を守る`) with `hiragana`
/// into clean `<ruby>` segments for both GPUI and Android Compose.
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

    // Take primary reading when alternatives are listed with `/`.
    let primary_reading = r.split('/').next().unwrap_or(r).trim();

    // If surface has bracketed notes/separators like `法律〔法〕を守る` or `運転する（機械を）`,
    // keep the surface clean and attach the reading only to the main expression (before brackets)
    // or fall back to a single clean segment without mangling characters.
    if s.chars().any(is_annotation_delim) {
        let split_pos = s.find(['〔', '（', '(']);
        if let Some(pos) = split_pos {
            let head = s[..pos].trim();
            let tail = &s[pos..];
            if !head.is_empty() && head.chars().any(is_kanji_char) {
                let mut segs = parse_furigana(head, primary_reading);
                segs.push(RubySegment {
                    base: tail.to_string(),
                    ruby: None,
                });
                return segs;
            }
        }
        let clean_r: String = primary_reading
            .chars()
            .filter(|c| !is_annotation_delim(*c))
            .collect();
        return vec![RubySegment {
            base: s.to_string(),
            ruby: if clean_r.is_empty() {
                None
            } else {
                Some(primary_reading.to_string())
            },
        }];
    }

    let s_chars: Vec<char> = s.chars().collect();
    let r_chars: Vec<char> = primary_reading.chars().collect();
    let r_hira: Vec<char> = r_chars
        .iter()
        .map(|&c| {
            let u = c as u32;
            if (0x30A1..=0x30F6).contains(&u) {
                char::from_u32(u - 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect();

    // Align internal okurigana runs (e.g. 食べ物 + たべもの -> 食[た] + べ + 物[もの]).
    let mut segments: Vec<RubySegment> = Vec::new();
    let mut si = 0usize;
    let mut ri = 0usize;

    while si < s_chars.len() {
        if is_kana_char(s_chars[si]) {
            let start = si;
            while si < s_chars.len() && is_kana_char(s_chars[si]) {
                let sh = katakana_to_hiragana(&s_chars[si].to_string())
                    .chars()
                    .next()
                    .unwrap_or(s_chars[si]);
                if ri < r_hira.len() && r_hira[ri] == sh {
                    ri += 1;
                }
                si += 1;
            }
            segments.push(RubySegment {
                base: s_chars[start..si].iter().collect(),
                ruby: None,
            });
            continue;
        }

        // Kanji run
        let k_start = si;
        while si < s_chars.len() && !is_kana_char(s_chars[si]) {
            si += 1;
        }
        let k_base: String = s_chars[k_start..si].iter().collect();

        if si >= s_chars.len() {
            // Trailing kanji run consumes the rest of reading.
            let ruby_str: String = r_chars[ri..].iter().collect();
            ri = r_chars.len();
            segments.push(RubySegment {
                base: k_base,
                ruby: if ruby_str.is_empty() {
                    None
                } else {
                    Some(ruby_str)
                },
            });
        } else {
            // Find the next kana anchor from surface inside reading (starting strictly after ri).
            let mut anchor_end = si;
            while anchor_end < s_chars.len() && is_kana_char(s_chars[anchor_end]) {
                anchor_end += 1;
            }
            let anchor_hira: Vec<char> = s_chars[si..anchor_end]
                .iter()
                .map(|&c| {
                    let u = c as u32;
                    if (0x30A1..=0x30F6).contains(&u) {
                        char::from_u32(u - 0x60).unwrap_or(c)
                    } else {
                        c
                    }
                })
                .collect();

            // Search from `ri + 1` so each kanji gets at least 1 mora of reading.
            let search_start = (ri + 1).min(r_hira.len());
            let found = if anchor_end == s_chars.len() {
                // Anchor is the trailing okurigana: match strictly at the end if possible.
                if r_hira.len() >= search_start + anchor_hira.len()
                    && r_hira[r_hira.len() - anchor_hira.len()..] == anchor_hira[..]
                {
                    Some(r_hira.len() - anchor_hira.len())
                } else {
                    None
                }
            } else {
                (search_start..=r_hira.len().saturating_sub(anchor_hira.len()))
                    .find(|&pos| r_hira[pos..pos + anchor_hira.len()] == anchor_hira[..])
            };

            if let Some(pos) = found {
                let ruby_str: String = r_chars[ri..pos].iter().collect();
                ri = pos;
                segments.push(RubySegment {
                    base: k_base,
                    ruby: if ruby_str.is_empty() {
                        None
                    } else {
                        Some(ruby_str)
                    },
                });
            } else {
                // Fallback: single ruby block covering the remaining surface & reading.
                let rest_base: String = s_chars[k_start..].iter().collect();
                let rest_ruby: String = r_chars[ri..].iter().collect();
                segments.push(RubySegment {
                    base: rest_base,
                    ruby: if rest_ruby.is_empty() {
                        None
                    } else {
                        Some(rest_ruby)
                    },
                });
                break;
            }
        }
    }

    segments
}
