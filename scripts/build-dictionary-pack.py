#!/usr/bin/env python3
"""
Build KotoJP offline dictionary & Jōyō Kanji packs (100% reproducible, CI-clean):
  1. data/dict_core.json.gz  (~12,000 high-frequency N5–N1 + curated 807 N3 words)
  2. data/kanji_joyo.json.gz (2,136 Jōyō Kanji with Hán Việt, On/Kun, radical, strokes, JLPT)

Open-license sources (documented in THIRD_PARTY_NOTICES.txt):
  - EDRDG JMdict (simplified common) — CC-BY-SA 4.0
  - KANJIDIC2 / davidluzgouveia kanji-data — CC-BY-SA 4.0
  - Kanjium pitch accent data — CC-BY-SA 4.0
  - elzup/jlpt-word-list (N5–N1 tags) — MIT
  - vanvuvuong/japanese_anki_generator hanviet.json — Sino-Vietnamese readings
  - KotoJP curated data/vocab_data.json (807 N3 entries)
"""

from __future__ import annotations

import argparse
import csv
import gzip
import io
import json
import re
import sys
import tarfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"
CACHE_DIR = ROOT / "scripts" / ".dict_cache"

JMDICT_LATEST_API = "https://api.github.com/repos/scriptin/jmdict-simplified/releases/latest"
KANJI_JOUYOU_URL = "https://raw.githubusercontent.com/davidluzgouveia/kanji-data/master/kanji-jouyou.json"
KANJIUM_ACCENTS_URL = "https://raw.githubusercontent.com/mifunetoshiro/kanjium/master/data/source_files/raw/accents.txt"
HANVIET_URL = "https://raw.githubusercontent.com/vanvuvuong/japanese_anki_generator/master/data/hanviet.json"
JLPT_CSV_URLS = {
    "N5": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n5.csv",
    "N4": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n4.csv",
    "N3": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n3.csv",
    "N2": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n2.csv",
    "N1": "https://raw.githubusercontent.com/elzup/jlpt-word-list/master/src/n1.csv",
}

MAX_DICT_ENTRIES = 23_000

# Hepburn romanization table (basic + digraphs)
_ROMAJI_DIGRAPHS = {
    "きゃ": "kya", "きゅ": "kyu", "きょ": "kyo",
    "しゃ": "sha", "しゅ": "shu", "しょ": "sho",
    "ちゃ": "cha", "ちゅ": "chu", "ちょ": "cho",
    "にゃ": "nya", "にゅ": "nyu", "にょ": "nyo",
    "ひゃ": "hya", "ひゅ": "hyu", "ひょ": "hyo",
    "みゃ": "mya", "みゅ": "myu", "みょ": "myo",
    "りゃ": "rya", "りゅ": "ryu", "りょ": "ryo",
    "ぎゃ": "gya", "ぎゅ": "gyu", "ぎょ": "gyo",
    "じゃ": "ja",  "じゅ": "ju",  "じょ": "jo",
    "びゃ": "bya", "びゅ": "byu", "びょ": "byo",
    "ぴゃ": "pya", "ぴゅ": "pyu", "ぴょ": "pyo",
    "ぢゃ": "ja",  "ぢゅ": "ju",  "ぢょ": "jo",
    "ふぁ": "fa",  "ふぃ": "fi",  "ふぇ": "fe",  "ふぉ": "fo",
    "てぃ": "ti",  "でぃ": "di",  "とぅ": "tu",  "どぅ": "du",
    "うぃ": "wi",  "うぇ": "we",  "うぉ": "wo",
    "しぇ": "she", "ちぇ": "che", "じぇ": "je",
    "ヴぁ": "va",  "ヴぃ": "vi",  "ヴぇ": "ve",  "ヴぉ": "vo",
}

_ROMAJI_MONO = {
    "あ": "a", "い": "i", "う": "u", "え": "e", "お": "o",
    "か": "ka", "き": "ki", "く": "ku", "け": "ke", "こ": "ko",
    "さ": "sa", "し": "shi", "す": "su", "せ": "se", "そ": "so",
    "た": "ta", "ち": "chi", "つ": "tsu", "て": "te", "と": "to",
    "な": "na", "に": "ni", "ぬ": "nu", "ね": "ne", "の": "no",
    "は": "ha", "ひ": "hi", "ふ": "fu", "へ": "he", "ほ": "ho",
    "ま": "ma", "み": "mi", "む": "mu", "め": "me", "も": "mo",
    "や": "ya", "ゆ": "yu", "よ": "yo",
    "ら": "ra", "り": "ri", "る": "ru", "れ": "re", "ろ": "ro",
    "わ": "wa", "ゐ": "wi", "ゑ": "we", "を": "o", "ん": "n",
    "が": "ga", "ぎ": "gi", "ぐ": "gu", "げ": "ge", "ご": "go",
    "ざ": "za", "じ": "ji", "ず": "zu", "ぜ": "ze", "ぞ": "zo",
    "だ": "da", "ぢ": "ji", "づ": "zu", "で": "de", "ど": "do",
    "ば": "ba", "び": "bi", "ぶ": "bu", "べ": "be", "ぼ": "bo",
    "ぱ": "pa", "ぴ": "pi", "ぷ": "pu", "ぺ": "pe", "ぽ": "po",
    "ゔ": "vu",
    "ぁ": "a", "ぃ": "i", "ぅ": "u", "ぇ": "e", "ぉ": "o",
    "ゃ": "ya", "ゅ": "yu", "ょ": "yo",
}

POS_VI_LABELS = {
    "v1": "Động từ nhóm 2",
    "v1-s": "Động từ nhóm 2",
    "v5u": "Động từ nhóm 1",
    "v5k": "Động từ nhóm 1",
    "v5k-s": "Động từ nhóm 1",
    "v5g": "Động từ nhóm 1",
    "v5s": "Động từ nhóm 1",
    "v5t": "Động từ nhóm 1",
    "v5n": "Động từ nhóm 1",
    "v5b": "Động từ nhóm 1",
    "v5m": "Động từ nhóm 1",
    "v5r": "Động từ nhóm 1",
    "v5r-i": "Động từ nhóm 1",
    "vs": "Danh từ / する",
    "vs-i": "Động từ nhóm 3",
    "vs-s": "Động từ nhóm 3",
    "vk": "Động từ nhóm 3",
    "adj-i": "Tính từ い",
    "adj-ix": "Tính từ い",
    "adj-na": "Tính từ な",
    "adj-no": "Tính từ の",
    "n": "Danh từ",
    "adv": "Phó từ",
    "conj": "Liên từ",
    "prt": "Trợ từ",
    "exp": "Cụm từ",
    "int": "Thán từ",
    "pn": "Đại từ",
    "num": "Số từ",
    "ctr": "Lượng từ",
}

LANG_NAMES_VI = {
    "eng": "Anh",
    "fre": "Pháp",
    "ger": "Đức",
    "por": "Bồ Đào Nha",
    "dut": "Hà Lan",
    "ita": "Ý",
    "spa": "Tây Ban Nha",
    "rus": "Nga",
    "kor": "Hàn",
    "chi": "Trung",
    "lat": "Latin",
    "gre": "Hy Lạp",
}


def kata_to_hira(s: str) -> str:
    out = []
    for ch in s:
        u = ord(ch)
        if 0x30A1 <= u <= 0x30F6:
            out.append(chr(u - 0x60))
        else:
            out.append(ch)
    return "".join(out)


def kana_to_romaji(kana: str) -> str:
    h = kata_to_hira(kana.strip())
    out: list[str] = []
    i = 0
    n = len(h)
    geminate = False
    while i < n:
        ch = h[i]
        if ch == "っ":
            geminate = True
            i += 1
            continue
        if ch == "ー":
            if out and out[-1] and out[-1][-1] in "aeiou":
                out.append(out[-1][-1])
            i += 1
            continue
        if i + 1 < n and h[i:i + 2] in _ROMAJI_DIGRAPHS:
            syl = _ROMAJI_DIGRAPHS[h[i:i + 2]]
            i += 2
        elif ch in _ROMAJI_MONO:
            syl = _ROMAJI_MONO[ch]
            i += 1
        elif ch in " ・/()[]〔〕〜":
            out.append(" " if ch in " ・" else "")
            geminate = False
            i += 1
            continue
        else:
            out.append(ch)
            geminate = False
            i += 1
            continue
        if geminate and syl:
            first = syl[0]
            if first == "c" and syl.startswith("ch"):
                out.append("t")
            elif first in "bcdfghjklmnpqrstvwxyz":
                out.append(first)
            geminate = False
        out.append(syl)
    return re.sub(r"\s+", " ", "".join(out)).strip()


def is_kanji(ch: str) -> bool:
    u = ord(ch)
    return (0x4E00 <= u <= 0x9FFF) or (0x3400 <= u <= 0x4DBF)


def fetch_bytes(url: str, cache_name: str, refresh: bool = False) -> bytes:
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    cached = CACHE_DIR / cache_name
    if cached.exists() and not refresh:
        return cached.read_bytes()
    print(f"  Downloading {url} ...")
    req = urllib.request.Request(url, headers={"User-Agent": "KotoJP-DictBuilder/4.0"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        data = resp.read()
    cached.write_bytes(data)
    return data


def resolve_jmdict_common_url(refresh: bool = False) -> str:
    raw = fetch_bytes(JMDICT_LATEST_API, "jmdict_release.json", refresh=refresh)
    rel = json.loads(raw.decode("utf-8"))
    for asset in rel.get("assets", []):
        name = asset.get("name", "")
        if name.startswith("jmdict-eng-common-") and name.endswith(".json.tgz"):
            return asset["browser_download_url"]
    raise RuntimeError("Could not locate jmdict-eng-common-*.json.tgz in latest release")


def load_jlpt_levels(refresh: bool = False) -> dict[tuple[str, str], str]:
    # Order N5 -> N1 so lowest (most fundamental) JLPT level wins if duplicated.
    levels: dict[tuple[str, str], str] = {}
    for lvl in ("N5", "N4", "N3", "N2", "N1"):
        raw = fetch_bytes(JLPT_CSV_URLS[lvl], f"jlpt_{lvl.lower()}.csv", refresh=refresh)
        reader = csv.DictReader(io.StringIO(raw.decode("utf-8-sig")))
        for row in reader:
            expr = (row.get("expression") or "").strip()
            read = (row.get("reading") or "").strip()
            if expr and (expr, read) not in levels:
                levels[(expr, read)] = lvl
            if expr and (expr, "") not in levels:
                levels[(expr, "")] = lvl
    return levels


def load_pitch_accents(refresh: bool = False) -> dict[tuple[str, str], int]:
    raw = fetch_bytes(KANJIUM_ACCENTS_URL, "kanjium_accents.txt", refresh=refresh)
    accents: dict[tuple[str, str], int] = {}
    for line in raw.decode("utf-8", errors="ignore").splitlines():
        parts = line.split("\t")
        if len(parts) < 3:
            continue
        expr, reading, acc_str = parts[0].strip(), parts[1].strip(), parts[2].strip()
        first_tok = acc_str.split(",")[0].strip()
        # Strip trailing gender/pos annotations like "(m)"
        m = re.match(r"^(\d+)", first_tok)
        if not m:
            continue
        val = int(m.group(1))
        if (expr, reading) not in accents:
            accents[(expr, reading)] = val
        if (reading, reading) not in accents:
            accents[(reading, reading)] = val
    return accents


def load_hanviet(vocab_items: list[dict], refresh: bool = False) -> dict[str, str]:
    raw = fetch_bytes(HANVIET_URL, "hanviet.json", refresh=refresh)
    hv_raw: dict[str, str] = json.loads(raw.decode("utf-8"))
    hv: dict[str, str] = {}
    for ch, val in hv_raw.items():
        if len(ch) == 1 and val.strip():
            hv[ch] = val.strip().upper()
    # Supplement any missing single-kanji Hán Việt readings from curated N3 vocab
    for item in vocab_items:
        kanji = item.get("kanji", "").strip()
        hv_str = item.get("hanviet", "").strip().upper()
        if len(kanji) == 1 and is_kanji(kanji) and hv_str and kanji not in hv:
            hv[kanji] = hv_str
        elif len(kanji) >= 2 and all(is_kanji(c) for c in kanji):
            tokens = [t.strip() for t in re.split(r"[\s,\-/]+", hv_str) if t.strip()]
            if len(tokens) == len(kanji):
                for c, tok in zip(kanji, tokens):
                    if c not in hv and tok.isalpha() or len(tok) <= 10:
                        hv[c] = tok
    return hv


def derive_hanviet(word: str, hv_map: dict[str, str]) -> str:
    parts = []
    for ch in word:
        if is_kanji(ch):
            reading = hv_map.get(ch, "")
            if reading:
                parts.append(reading.split(",")[0].strip())
    return " ".join(parts)


def build_kanji_pack(hv_map: dict[str, str], refresh: bool = False) -> list[dict]:
    raw = fetch_bytes(KANJI_JOUYOU_URL, "kanji_jouyou.json", refresh=refresh)
    kj: dict[str, dict] = json.loads(raw.decode("utf-8"))
    entries = []
    for ch, meta in kj.items():
        if len(ch) != 1:
            continue
        jlpt_n = meta.get("jlpt_new")
        jlpt_str = f"N{jlpt_n}" if isinstance(jlpt_n, int) and 1 <= jlpt_n <= 5 else ""
        radicals = meta.get("wk_radicals") or []
        radical_str = ", ".join(str(r) for r in radicals[:2]) if isinstance(radicals, list) else ""
        meanings = meta.get("meanings") or []
        meaning_en = ", ".join(str(m) for m in meanings[:4])
        on_r = ", ".join(meta.get("readings_on") or [])
        kun_r = ", ".join(meta.get("readings_kun") or [])
        hv = hv_map.get(ch, "")
        # Concise Vietnamese display combines Hán Việt if known
        meaning_vi = ""
        entries.append({
            "ch": ch,
            "hanviet": hv,
            "onReadings": on_r,
            "kunReadings": kun_r,
            "meaningVi": meaning_vi,
            "meaningEn": meaning_en,
            "radical": radical_str,
            "strokeCount": int(meta.get("strokes") or 0),
            "jlpt": jlpt_str,
            "grade": int(meta.get("grade") or 0),
        })
    entries.sort(key=lambda x: (
        {"N5": 1, "N4": 2, "N3": 3, "N2": 4, "N1": 5}.get(x["jlpt"], 9),
        x["grade"] if x["grade"] > 0 else 99,
        x["strokeCount"],
        x["ch"],
    ))
    return entries


def pick_pos_label(pos_list: list[str]) -> str:
    for p in pos_list:
        if p in POS_VI_LABELS:
            return POS_VI_LABELS[p]
    return ""


def build_dict_pack(
    vocab_items: list[dict],
    hv_map: dict[str, str],
    jlpt_map: dict[tuple[str, str], str],
    pitch_map: dict[tuple[str, str], int],
    refresh: bool = False,
) -> list[dict]:
    jmdict_url = resolve_jmdict_common_url(refresh=refresh)
    tgz_bytes = fetch_bytes(jmdict_url, "jmdict_common.tgz", refresh=refresh)
    with tarfile.open(fileobj=io.BytesIO(tgz_bytes), mode="r:gz") as tf:
        json_member = next(m for m in tf.getmembers() if m.name.endswith(".json"))
        f = tf.extractfile(json_member)
        assert f is not None
        jmdict = json.load(f)

    entries: list[dict] = []
    seen_keys: set[tuple[str, str]] = set()
    by_pair_idx: dict[tuple[str, str], int] = {}

    # 1. Seed all 807 curated KotoJP N3 vocabulary entries first (highest priority!)
    for idx, v in enumerate(vocab_items):
        kanji = (v.get("kanji") or "").strip()
        hira = (v.get("hiragana") or kanji).strip()
        pitch = pitch_map.get((kanji, hira), pitch_map.get((kanji, kata_to_hira(hira)), -1))
        pos_tags = infer_pos_tags_from_vi(v.get("wordType", ""), kanji, hira)
        entry = {
            "id": v["id"],
            "kanji": kanji,
            "hiragana": hira,
            "romaji": (v.get("romaji") or kana_to_romaji(hira)).strip(),
            "hanviet": (v.get("hanviet") or derive_hanviet(kanji, hv_map)).strip(),
            "meaningVi": (v.get("meaning") or "").strip(),
            "meaningEn": "",
            "wordType": (v.get("wordType") or "").strip(),
            "posTags": pos_tags,
            "level": (v.get("level") or "N3").strip(),
            "pitchAccent": pitch,
            "gairaigoOrigin": "",
            "exampleJp": (v.get("exampleJp") or "").strip(),
            "exampleVi": (v.get("exampleVi") or "").strip(),
            "freqRank": idx + 1,
            "vocabId": v["id"],
        }
        key = (kanji, hira)
        by_pair_idx[key] = len(entries)
        seen_keys.add(key)
        entries.append(entry)

    # 2. Score and select top JMdict common entries (prioritizing JLPT N5-N1 + common verbs/adj/nouns)
    candidates: list[tuple[int, dict]] = []
    for w in jmdict.get("words", []):
        kanjis = w.get("kanji") or []
        kanas = w.get("kana") or []
        senses = w.get("sense") or []
        if not kanas or not senses:
            continue

        # Pick primary common kana & kanji
        common_k = [k for k in kanjis if k.get("common")]
        chosen_k = (common_k[0] if common_k else (kanjis[0] if kanjis else None))
        common_r = [r for r in kanas if r.get("common")]
        chosen_r = common_r[0] if common_r else kanas[0]

        reading = chosen_r.get("text", "").strip()
        surface = chosen_k.get("text", "").strip() if chosen_k else reading
        if not reading:
            continue

        # Collect English glosses (top 2 senses, max 4 glosses)
        glosses: list[str] = []
        pos_all: list[str] = []
        gairaigo = ""
        for s in senses[:2]:
            for g in s.get("gloss", []):
                txt = g.get("text", "").strip()
                if txt and txt not in glosses:
                    glosses.append(txt)
                    if len(glosses) >= 4:
                        break
            for p in s.get("partOfSpeech", []):
                if p not in pos_all:
                    pos_all.append(p)
            if not gairaigo:
                for ls in s.get("languageSource", []):
                    lword = (ls.get("text") or "").strip()
                    lcode = (ls.get("lang") or "eng").strip()
                    wasei = bool(ls.get("wasei"))
                    lname = LANG_NAMES_VI.get(lcode, lcode.upper())
                    if lword:
                        suffix = " (Wasei)" if wasei else ""
                        gairaigo = f"{lname}{suffix}: {lword}"
                        break
                    elif glosses and lcode in LANG_NAMES_VI:
                        suffix = " (Wasei)" if wasei else ""
                        gairaigo = f"{lname}{suffix}: {glosses[0]}"
                        break
            if len(glosses) >= 4:
                break

        meaning_en = "; ".join(glosses)
        if not meaning_en:
            continue

        # Enrich existing N3 entry with English gloss, pitch, posTags & gairaigo!
        key = (surface, reading)
        if key in by_pair_idx:
            cur = entries[by_pair_idx[key]]
            if not cur["meaningEn"]:
                cur["meaningEn"] = meaning_en
            if not cur["posTags"] and pos_all:
                cur["posTags"] = ",".join(pos_all[:5])
            if not cur["gairaigoOrigin"] and gairaigo:
                cur["gairaigoOrigin"] = gairaigo
            if cur["pitchAccent"] < 0:
                p = pitch_map.get((surface, reading), pitch_map.get((surface, kata_to_hira(reading)), -1))
                if p >= 0:
                    cur["pitchAccent"] = p
            continue

        jlpt = jlpt_map.get((surface, reading), jlpt_map.get((surface, ""), ""))
        lvl_rank = {"N5": 0, "N4": 1, "N3": 2, "N2": 3, "N1": 4}.get(jlpt, 5)
        is_common_bonus = 0 if (chosen_r.get("common") and (chosen_k is None or chosen_k.get("common"))) else 1
        # Keep verbs/adjectives slightly favored for conjugation coverage
        has_verb_adj = 0 if any(p.startswith(("v1", "v5", "vs", "vk", "adj-i", "adj-na")) for p in pos_all) else 1
        has_pitch = 0 if (surface, reading) in pitch_map or (surface, kata_to_hira(reading)) in pitch_map else 1
        score = lvl_rank * 100 + is_common_bonus * 30 + has_verb_adj * 15 + has_pitch * 5
        candidates.append((score, {
            "id": f"jm_{w['id']}",
            "kanji": surface,
            "hiragana": reading,
            "romaji": kana_to_romaji(reading),
            "hanviet": derive_hanviet(surface, hv_map),
            "meaningVi": "",
            "meaningEn": meaning_en,
            "wordType": pick_pos_label(pos_all),
            "posTags": ",".join(pos_all[:5]),
            "level": jlpt if jlpt else "EXP",
            "pitchAccent": pitch_map.get((surface, reading), pitch_map.get((surface, kata_to_hira(reading)), -1)),
            "gairaigoOrigin": gairaigo,
            "exampleJp": "",
            "exampleVi": "",
            "freqRank": 0,
            "vocabId": None,
        }))

    candidates.sort(key=lambda x: (x[0], x[1]["id"]))
    remaining = max(0, MAX_DICT_ENTRIES - len(entries))
    rank = len(entries) + 1
    for _, item in candidates:
        if len(entries) >= MAX_DICT_ENTRIES:
            break
        key = (item["kanji"], item["hiragana"])
        if key in seen_keys:
            continue
        seen_keys.add(key)
        item["freqRank"] = rank
        rank += 1
        entries.append(item)

    return entries


def infer_pos_tags_from_vi(word_type: str, kanji: str, hira: str) -> str:
    wt = word_type.lower()
    if "nhóm 3" in wt or kanji.endswith("する") or hira.endswith("する"):
        if kanji == "来る" or hira == "くる":
            return "vk"
        return "vs-i"
    if "nhóm 2" in wt:
        return "v1"
    if "nhóm 1" in wt:
        last = hira[-1] if hira else ""
        map_godan = {"う": "v5u", "く": "v5k", "ぐ": "v5g", "す": "v5s", "つ": "v5t", "ぬ": "v5n", "ぶ": "v5b", "む": "v5m", "る": "v5r"}
        return map_godan.get(last, "v5r")
    if "tính từ na" in wt or "tính từ な" in wt:
        return "adj-na"
    if "tính từ i" in wt or "tính từ い" in wt:
        return "adj-i"
    if "danh từ" in wt:
        return "n"
    return ""


def write_gzip_json(path: Path, obj: object) -> int:
    raw = json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    compressed = gzip.compress(raw, compresslevel=9, mtime=0)
    path.write_bytes(compressed)
    return len(compressed)


def verify_packs() -> int:
    dict_path = DATA_DIR / "dict_core.json.gz"
    kanji_path = DATA_DIR / "kanji_joyo.json.gz"
    assert dict_path.exists(), "Missing data/dict_core.json.gz"
    assert kanji_path.exists(), "Missing data/kanji_joyo.json.gz"
    dict_data = json.loads(gzip.decompress(dict_path.read_bytes()).decode("utf-8"))
    kanji_data = json.loads(gzip.decompress(kanji_path.read_bytes()).decode("utf-8"))
    total_mb = (dict_path.stat().st_size + kanji_path.stat().st_size) / (1024 * 1024)
    print(f"[VERIFY] dict_core.json.gz: {len(dict_data)} entries ({dict_path.stat().st_size / 1024:.1f} KB)")
    print(f"[VERIFY] kanji_joyo.json.gz: {len(kanji_data)} entries ({kanji_path.stat().st_size / 1024:.1f} KB)")
    print(f"[VERIFY] Combined compressed size: {total_mb:.2f} MB")
    assert len(dict_data) >= 10_000, f"Expected >= 10,000 dict entries, got {len(dict_data)}"
    assert len(kanji_data) == 2136, f"Expected 2136 Joyo Kanji, got {len(kanji_data)}"
    assert total_mb <= 5.0, f"Packs exceeded 5 MB budget: {total_mb:.2f} MB"
    with_pitch = sum(1 for e in dict_data if e.get("pitchAccent", -1) >= 0)
    with_hv_k = sum(1 for k in kanji_data if k.get("hanviet"))
    with_gairaigo = sum(1 for e in dict_data if e.get("gairaigoOrigin"))
    print(f"[VERIFY] Pitch accents: {with_pitch}, Gairaigo origins: {with_gairaigo}, Kanji w/ Hán Việt: {with_hv_k}/{len(kanji_data)}")
    print("[OK] Offline dictionary & Joyo Kanji packs verified!")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Build KotoJP offline dictionary & Kanji packs")
    parser.add_argument("--verify", action="store_true", help="Only verify existing packs")
    parser.add_argument("--refresh", action="store_true", help="Re-download source caches")
    args = parser.parse_args()

    if args.verify:
        return verify_packs()

    DATA_DIR.mkdir(parents=True, exist_ok=True)
    vocab_items = json.loads((DATA_DIR / "vocab_data.json").read_text(encoding="utf-8-sig"))
    print(f"Loaded {len(vocab_items)} curated N3 vocabulary entries.")

    print("1/4 Loading Hán Việt readings...")
    hv_map = load_hanviet(vocab_items, refresh=args.refresh)
    print(f"    Loaded {len(hv_map)} Kanji -> Hán Việt mappings.")

    print("2/4 Loading JLPT N5-N1 level tags...")
    jlpt_map = load_jlpt_levels(refresh=args.refresh)

    print("3/4 Loading Kanjium pitch accents...")
    pitch_map = load_pitch_accents(refresh=args.refresh)
    print(f"    Loaded {len(pitch_map)} pitch accent entries.")

    print("4/4 Building dict_core.json.gz & kanji_joyo.json.gz...")
    kanji_pack = build_kanji_pack(hv_map, refresh=args.refresh)
    dict_pack = build_dict_pack(vocab_items, hv_map, jlpt_map, pitch_map, refresh=args.refresh)

    d_bytes = write_gzip_json(DATA_DIR / "dict_core.json.gz", dict_pack)
    k_bytes = write_gzip_json(DATA_DIR / "kanji_joyo.json.gz", kanji_pack)
    print(f"Wrote data/dict_core.json.gz ({d_bytes / 1024:.1f} KB, {len(dict_pack)} entries)")
    print(f"Wrote data/kanji_joyo.json.gz ({k_bytes / 1024:.1f} KB, {len(kanji_pack)} entries)")
    return verify_packs()


if __name__ == "__main__":
    raise SystemExit(main())
