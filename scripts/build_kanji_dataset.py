#!/usr/bin/env python3
"""
Build nihongo-core/data/kanji_n3_soumatome.json combining:
  - 336 Kanji from kanji_n3_soumatome.pdf (soumatome_kanji_raw.json)
  - All Kanji appearing in vocab_data.json
  - Readings & stroke counts from open-source kanji-data (davidluzgouveia/kanji-data)
  - Stroke order SVG paths from KanjiVG (KanjiVG/kanjivg)
  - Han-Viet & Vietnamese meanings cross-referenced from vocab_data.json
"""

import json
import re
import urllib.request
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RAW_SOUMATOME = ROOT / "nihongo-core" / "data" / "soumatome_kanji_raw.json"
VOCAB_PATH = ROOT / "vocab_data.json"
OUT_PATH = ROOT / "nihongo-core" / "data" / "kanji_n3_soumatome.json"
CACHE_DIR = ROOT / "scripts" / ".cache"

KANJI_DATA_URL = "https://raw.githubusercontent.com/davidluzgouveia/kanji-data/master/kanji.json"
KANJIVG_SVG_URL = "https://raw.githubusercontent.com/KanjiVG/kanjivg/master/kanji/{code:05x}.svg"


def is_kanji(c: str) -> bool:
    u = ord(c)
    return 0x4E00 <= u <= 0x9FFF or 0x3400 <= u <= 0x4DBF


def fetch_bytes(url: str, timeout: int = 15) -> bytes | None:
    try:
        req = urllib.request.Request(url, headers={"User-Agent": "NihonGO-DataPipeline/1.0"})
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            return resp.read()
    except Exception:
        return None


def load_kanji_dict() -> dict:
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    cache_file = CACHE_DIR / "kanji_data.json"
    if cache_file.exists():
        return json.loads(cache_file.read_text(encoding="utf-8"))
    raw = fetch_bytes(KANJI_DATA_URL, timeout=30)
    if raw:
        cache_file.write_bytes(raw)
        return json.loads(raw.decode("utf-8"))
    return {}


def fetch_kanjivg_strokes(ch: str) -> list[str]:
    svg_dir = CACHE_DIR / "kanjivg"
    svg_dir.mkdir(parents=True, exist_ok=True)
    code = ord(ch)
    f = svg_dir / f"{code:05x}.svg"
    if f.exists():
        raw = f.read_bytes()
    else:
        raw = fetch_bytes(KANJIVG_SVG_URL.format(code=code), timeout=15)
        if not raw:
            return []
        f.write_bytes(raw)
    try:
        root = ET.fromstring(raw)
        paths = []
        for elem in root.iter():
            if elem.tag.endswith("path"):
                d = elem.attrib.get("d")
                if d:
                    paths.append(d)
        return paths
    except Exception:
        return []


def extract_hanviet_map(vocabs: list[dict]) -> dict[str, tuple[str, list[str]]]:
    """Infer single-kanji Han-Viet from compound vocab entries where len(kanji_chars) == len(hanviet_words)."""
    hv_map: dict[str, str] = {}
    meanings_map: dict[str, list[str]] = {}
    for v in vocabs:
        k_chars = [c for c in v.get("kanji", "") if is_kanji(c)]
        hv_raw = v.get("hanviet", "").strip()
        # Clean annotations like "(ở Nhật là Tỉnh)" or "-"
        hv_clean = re.sub(r"\([^)]*\)", "", hv_raw)
        hv_words = [w.strip() for w in re.split(r"[\s\-·,/]+", hv_clean) if w.strip()]
        if len(k_chars) == len(hv_words) and len(k_chars) >= 1:
            for ch, hv in zip(k_chars, hv_words):
                if ch not in hv_map and hv.isalpha() or len(hv) >= 2:
                    hv_map[ch] = hv.upper()
        for ch in k_chars:
            meanings_map.setdefault(ch, [])
            if len(meanings_map[ch]) < 3:
                meanings_map[ch].append(f"{v['kanji']} ({v['meaning'].split(',')[0].strip()})")
    return {ch: (hv_map.get(ch, ""), meanings_map.get(ch, [])) for ch in set(list(hv_map.keys()) + list(meanings_map.keys()))}


def main():
    soumatome = json.loads(RAW_SOUMATOME.read_text(encoding="utf-8"))
    vocabs = json.loads(VOCAB_PATH.read_text(encoding="utf-8-sig"))
    kdict = load_kanji_dict()
    hv_info = extract_hanviet_map(vocabs)

    soumatome_by_char = {x["kanji"]: x for x in soumatome}
    all_chars = list(dict.fromkeys(
        [x["kanji"] for x in soumatome]
        + [c for v in vocabs for c in v.get("kanji", "") if is_kanji(c)]
    ))
    print(f"Total unique Kanji to process: {len(all_chars)} (Soumatome={len(soumatome)}, Dict={len(kdict)})")

    # Fetch KanjiVG strokes concurrently
    strokes_by_char: dict[str, list[str]] = {}
    with ThreadPoolExecutor(max_workers=16) as ex:
        futs = {ex.submit(fetch_kanjivg_strokes, ch): ch for ch in all_chars}
        for fut in as_completed(futs):
            ch = futs[fut]
            strokes_by_char[ch] = fut.result()

    entries = []
    for ch in all_chars:
        sm = soumatome_by_char.get(ch)
        kd = kdict.get(ch, {})
        hv, ex_words = hv_info.get(ch, ("", []))
        strokes = strokes_by_char.get(ch, [])
        stroke_count = kd.get("strokes") or len(strokes) or 0
        onyomi = ", ".join(kd.get("readings_on", [])[:4])
        kunyomi = ", ".join(kd.get("readings_kun", [])[:4])
        en_meanings = ", ".join(kd.get("meanings", [])[:4])
        if ex_words and en_meanings:
            meaning_vi = f"{en_meanings} | Từ ghép: {'; '.join(ex_words[:2])}"
        elif ex_words:
            meaning_vi = f"Từ ghép: {'; '.join(ex_words[:2])}"
        else:
            meaning_vi = en_meanings or "Kanji N3"

        jlpt = kd.get("jlpt_new")
        level = f"N{jlpt}" if jlpt else ("N3" if sm else "N4")

        entries.append({
            "kanji": ch,
            "soumatome_index": sm["soumatome_index"] if sm else None,
            "soumatome_page": sm["soumatome_page"] if sm else None,
            "hanviet": hv,
            "onyomi": onyomi,
            "kunyomi": kunyomi,
            "meaning_vi": meaning_vi,
            "stroke_count": stroke_count,
            "radical": "",
            "strokes_svg": strokes,
            "level": level,
        })

    OUT_PATH.write_text(json.dumps(entries, ensure_ascii=False), encoding="utf-8")
    with_strokes = sum(1 for e in entries if e["strokes_svg"])
    print(f"Wrote {len(entries)} Kanji entries ({with_strokes} with KanjiVG strokes) to {OUT_PATH}")


if __name__ == "__main__":
    main()
