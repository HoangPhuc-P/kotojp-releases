use crate::models::ConjugationRow;

/// Generate a Vietnamese-labeled conjugation table for Japanese verbs (10 forms)
/// and adjectives (6 forms) based on JMdict `pos_tags` or word ending heuristics.
pub fn conjugate_word(surface: &str, reading: &str, pos_tags: &str) -> Vec<ConjugationRow> {
    let s = surface.trim();
    let r = if reading.trim().is_empty() {
        s
    } else {
        reading.trim()
    };
    if s.is_empty() {
        return Vec::new();
    }

    let tags: Vec<&str> = pos_tags
        .split(',')
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .collect();
    let has = |prefix: &str| tags.iter().any(|t| *t == prefix || t.starts_with(prefix));

    // Irregular する / compound 〜する
    if has("vs-i")
        || has("vs-s")
        || ((has("vs") || s.ends_with("する")) && r.ends_with("する"))
        || s == "する"
    {
        let stem_s = s.strip_suffix("する").unwrap_or(s);
        let stem_r = r.strip_suffix("する").unwrap_or(r);
        return vec![
            row("Từ điển", format!("{stem_s}する"), format!("{stem_r}する")),
            row(
                "Lịch sự",
                format!("{stem_s}します"),
                format!("{stem_r}します"),
            ),
            row(
                "Phủ định",
                format!("{stem_s}しない"),
                format!("{stem_r}しない"),
            ),
            row("Quá khứ", format!("{stem_s}した"), format!("{stem_r}した")),
            row(
                "Quá khứ PĐ",
                format!("{stem_s}しなかった"),
                format!("{stem_r}しなかった"),
            ),
            row("Thể て", format!("{stem_s}して"), format!("{stem_r}して")),
            row(
                "Khả năng",
                format!("{stem_s}できる"),
                format!("{stem_r}できる"),
            ),
            row(
                "Bị động",
                format!("{stem_s}される"),
                format!("{stem_r}される"),
            ),
            row(
                "Sai khiến",
                format!("{stem_s}させる"),
                format!("{stem_r}させる"),
            ),
            row(
                "Ý chí",
                format!("{stem_s}しよう"),
                format!("{stem_r}しよう"),
            ),
        ];
    }

    // Irregular 来る / くる
    if has("vk") || s == "来る" || r == "くる" {
        let prefix = if s.ends_with("来る") {
            s.strip_suffix("来る").unwrap_or("")
        } else {
            ""
        };
        let r_pre = r.strip_suffix("くる").unwrap_or("");
        let ku = if prefix.is_empty() && s == "来る" {
            "来"
        } else {
            "く"
        };
        return vec![
            row("Từ điển", format!("{prefix}{ku}る"), format!("{r_pre}くる")),
            row(
                "Lịch sự",
                format!("{prefix}{ku}ます"),
                format!("{r_pre}きます"),
            ),
            row(
                "Phủ định",
                format!("{prefix}{ku}ない"),
                format!("{r_pre}こない"),
            ),
            row("Quá khứ", format!("{prefix}{ku}た"), format!("{r_pre}きた")),
            row(
                "Quá khứ PĐ",
                format!("{prefix}{ku}なかった"),
                format!("{r_pre}こなかった"),
            ),
            row("Thể て", format!("{prefix}{ku}て"), format!("{r_pre}きて")),
            row(
                "Khả năng",
                format!("{prefix}{ku}られる"),
                format!("{r_pre}こられる"),
            ),
            row(
                "Bị động",
                format!("{prefix}{ku}られる"),
                format!("{r_pre}こられる"),
            ),
            row(
                "Sai khiến",
                format!("{prefix}{ku}させる"),
                format!("{r_pre}こさせる"),
            ),
            row(
                "Ý chí",
                format!("{prefix}{ku}よう"),
                format!("{r_pre}こよう"),
            ),
        ];
    }

    // Ichidan (Group 2)
    if has("v1") && s.ends_with('る') && r.ends_with('る') {
        let stem_s = s.strip_suffix('る').unwrap_or(s);
        let stem_r = r.strip_suffix('る').unwrap_or(r);
        return vec![
            row("Từ điển", format!("{stem_s}る"), format!("{stem_r}る")),
            row("Lịch sự", format!("{stem_s}ます"), format!("{stem_r}ます")),
            row("Phủ định", format!("{stem_s}ない"), format!("{stem_r}ない")),
            row("Quá khứ", format!("{stem_s}た"), format!("{stem_r}た")),
            row(
                "Quá khứ PĐ",
                format!("{stem_s}なかった"),
                format!("{stem_r}なかった"),
            ),
            row("Thể て", format!("{stem_s}て"), format!("{stem_r}て")),
            row(
                "Khả năng",
                format!("{stem_s}られる"),
                format!("{stem_r}られる"),
            ),
            row(
                "Bị động",
                format!("{stem_s}られる"),
                format!("{stem_r}られる"),
            ),
            row(
                "Sai khiến",
                format!("{stem_s}させる"),
                format!("{stem_r}させる"),
            ),
            row("Ý chí", format!("{stem_s}よう"), format!("{stem_r}よう")),
        ];
    }

    // Godan (Group 1)
    if let Some(godan) = godan_table(s, r, &tags) {
        return godan;
    }

    // i-adjective
    if (has("adj-i") || has("adj-ix")) && s.ends_with('い') && r.ends_with('い') {
        if s == "いい" || s == "良い" {
            let (base_s, yo_s) = if s == "良い" {
                ("良い", "良")
            } else {
                ("いい", "よ")
            };
            return vec![
                row("Từ điển", base_s.into(), "いい".into()),
                row("Lịch sự", format!("{base_s}です"), "いいです".into()),
                row("Phủ định", format!("{yo_s}くない"), "よくない".into()),
                row("Quá khứ", format!("{yo_s}かった"), "よかった".into()),
                row(
                    "Quá khứ PĐ",
                    format!("{yo_s}くなかった"),
                    "よくなかった".into(),
                ),
                row("Thể て", format!("{yo_s}くて"), "よくて".into()),
            ];
        }
        let stem_s = s.strip_suffix('い').unwrap_or(s);
        let stem_r = r.strip_suffix('い').unwrap_or(r);
        return vec![
            row("Từ điển", format!("{stem_s}い"), format!("{stem_r}い")),
            row(
                "Lịch sự",
                format!("{stem_s}いです"),
                format!("{stem_r}いです"),
            ),
            row(
                "Phủ định",
                format!("{stem_s}くない"),
                format!("{stem_r}くない"),
            ),
            row(
                "Quá khứ",
                format!("{stem_s}かった"),
                format!("{stem_r}かった"),
            ),
            row(
                "Quá khứ PĐ",
                format!("{stem_s}くなかった"),
                format!("{stem_r}くなかった"),
            ),
            row("Thể て", format!("{stem_s}くて"), format!("{stem_r}くて")),
        ];
    }

    // na-adjective
    if has("adj-na") {
        let stem_s = s.strip_suffix('な').unwrap_or(s);
        let stem_r = r.strip_suffix('な').unwrap_or(r);
        return vec![
            row("Từ điển", format!("{stem_s}な"), format!("{stem_r}な")),
            row("Lịch sự", format!("{stem_s}です"), format!("{stem_r}です")),
            row(
                "Phủ định",
                format!("{stem_s}じゃない"),
                format!("{stem_r}じゃない"),
            ),
            row(
                "Quá khứ",
                format!("{stem_s}だった"),
                format!("{stem_r}だった"),
            ),
            row(
                "Quá khứ PĐ",
                format!("{stem_s}じゃなかった"),
                format!("{stem_r}じゃなかった"),
            ),
            row("Thể て", format!("{stem_s}で"), format!("{stem_r}で")),
        ];
    }

    Vec::new()
}

fn godan_table(s: &str, r: &str, tags: &[&str]) -> Option<Vec<ConjugationRow>> {
    let has = |p: &str| tags.iter().any(|t| *t == p || t.starts_with(p));
    let (ending, a, i, e, o, te, ta) = if has("v5u") {
        ('う', "わ", "い", "え", "お", "って", "った")
    } else if has("v5k-s") {
        ('く', "か", "き", "け", "こ", "って", "った")
    } else if has("v5k") {
        ('く', "か", "き", "け", "こ", "いて", "いた")
    } else if has("v5g") {
        ('ぐ', "が", "ぎ", "げ", "ご", "いで", "いだ")
    } else if has("v5s") {
        ('す', "さ", "し", "せ", "そ", "して", "した")
    } else if has("v5t") {
        ('つ', "た", "ち", "て", "と", "って", "った")
    } else if has("v5n") {
        ('ぬ', "な", "に", "ね", "の", "んで", "んだ")
    } else if has("v5b") {
        ('ぶ', "ば", "び", "べ", "ぼ", "んで", "んだ")
    } else if has("v5m") {
        ('む', "ま", "み", "め", "も", "んで", "んだ")
    } else if has("v5r") {
        ('る', "ら", "り", "れ", "ろ", "って", "った")
    } else {
        return None;
    };

    let stem_s = s.strip_suffix(ending)?;
    let stem_r = r.strip_suffix(ending)?;

    Some(vec![
        row(
            "Từ điển",
            format!("{stem_s}{ending}"),
            format!("{stem_r}{ending}"),
        ),
        row(
            "Lịch sự",
            format!("{stem_s}{i}ます"),
            format!("{stem_r}{i}ます"),
        ),
        row(
            "Phủ định",
            format!("{stem_s}{a}ない"),
            format!("{stem_r}{a}ない"),
        ),
        row("Quá khứ", format!("{stem_s}{ta}"), format!("{stem_r}{ta}")),
        row(
            "Quá khứ PĐ",
            format!("{stem_s}{a}なかった"),
            format!("{stem_r}{a}なかった"),
        ),
        row("Thể て", format!("{stem_s}{te}"), format!("{stem_r}{te}")),
        row(
            "Khả năng",
            format!("{stem_s}{e}る"),
            format!("{stem_r}{e}る"),
        ),
        row(
            "Bị động",
            format!("{stem_s}{a}れる"),
            format!("{stem_r}{a}れる"),
        ),
        row(
            "Sai khiến",
            format!("{stem_s}{a}せる"),
            format!("{stem_r}{a}せる"),
        ),
        row("Ý chí", format!("{stem_s}{o}う"), format!("{stem_r}{o}う")),
    ])
}

fn row(form_name: &str, japanese: String, reading: String) -> ConjugationRow {
    let romaji = kana_to_simple_romaji(&reading);
    ConjugationRow {
        form_name: form_name.to_string(),
        japanese,
        reading,
        romaji,
    }
}

fn kana_to_simple_romaji(kana: &str) -> String {
    let chars: Vec<char> = kana.chars().collect();
    let mut out = String::with_capacity(chars.len() * 2);
    let mut geminate = false;
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == 'っ' {
            geminate = true;
            i += 1;
            continue;
        }
        let syl = if i + 1 < chars.len() {
            match (ch, chars[i + 1]) {
                ('き', 'ゃ') => Some("kya"),
                ('き', 'ゅ') => Some("kyu"),
                ('き', 'ょ') => Some("kyo"),
                ('し', 'ゃ') => Some("sha"),
                ('し', 'ゅ') => Some("shu"),
                ('し', 'ょ') => Some("sho"),
                ('ち', 'ゃ') => Some("cha"),
                ('ち', 'ゅ') => Some("chu"),
                ('ち', 'ょ') => Some("cho"),
                ('じ', 'ゃ') => Some("ja"),
                ('じ', 'ゅ') => Some("ju"),
                ('じ', 'ょ') => Some("jo"),
                ('り', 'ゃ') => Some("rya"),
                ('り', 'ゅ') => Some("ryu"),
                ('り', 'ょ') => Some("ryo"),
                ('に', 'ゃ') => Some("nya"),
                ('に', 'ゅ') => Some("nyu"),
                ('に', 'ょ') => Some("nyo"),
                _ => None,
            }
        } else {
            None
        };
        if let Some(d) = syl {
            if geminate {
                out.push(d.chars().next().unwrap_or('t'));
                geminate = false;
            }
            out.push_str(d);
            i += 2;
            continue;
        }
        let m = match ch {
            'あ' => "a",
            'い' => "i",
            'う' => "u",
            'え' => "e",
            'お' => "o",
            'か' => "ka",
            'き' => "ki",
            'く' => "ku",
            'け' => "ke",
            'こ' => "ko",
            'さ' => "sa",
            'し' => "shi",
            'す' => "su",
            'せ' => "se",
            'そ' => "so",
            'た' => "ta",
            'ち' => "chi",
            'つ' => "tsu",
            'て' => "te",
            'と' => "to",
            'な' => "na",
            'に' => "ni",
            'ぬ' => "nu",
            'ね' => "ne",
            'の' => "no",
            'は' => "ha",
            'ひ' => "hi",
            'ふ' => "fu",
            'へ' => "he",
            'ほ' => "ho",
            'ま' => "ma",
            'み' => "mi",
            'む' => "mu",
            'め' => "me",
            'も' => "mo",
            'や' => "ya",
            'ゆ' => "yu",
            'よ' => "yo",
            'ら' => "ra",
            'り' => "ri",
            'る' => "ru",
            'れ' => "re",
            'ろ' => "ro",
            'わ' => "wa",
            'を' => "o",
            'ん' => "n",
            'が' => "ga",
            'ぎ' => "gi",
            'ぐ' => "gu",
            'げ' => "ge",
            'ご' => "go",
            'ざ' => "za",
            'じ' => "ji",
            'ず' => "zu",
            'ぜ' => "ze",
            'ぞ' => "zo",
            'だ' => "da",
            'ぢ' => "ji",
            'づ' => "zu",
            'で' => "de",
            'ど' => "do",
            'ば' => "ba",
            'び' => "bi",
            'ぶ' => "bu",
            'べ' => "be",
            'ぼ' => "bo",
            'ぱ' => "pa",
            'ぴ' => "pi",
            'ぷ' => "pu",
            'ぺ' => "pe",
            'ぽ' => "po",
            _ => "",
        };
        if !m.is_empty() {
            if geminate {
                let f = m.chars().next().unwrap_or('t');
                out.push(if m.starts_with("ch") { 't' } else { f });
                geminate = false;
            }
            out.push_str(m);
        } else {
            out.push(ch);
            geminate = false;
        }
        i += 1;
    }
    out
}
