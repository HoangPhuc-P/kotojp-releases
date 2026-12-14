#!/usr/bin/env python3
"""
Extract all 336 N3 Kanji and page numbers from kanji_n3_soumatome.pdf
using the PDF's embedded ToUnicode CMaps.
"""

import json
import re
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PDF_PATH = ROOT / "kanji_n3_soumatome.pdf"
OUT_PATH = ROOT / "nihongo-core" / "data" / "soumatome_kanji_raw.json"


def get_stream(objs: dict[int, bytes], oid: int) -> bytes:
    b = objs[oid]
    s = b.find(b"stream") + 6
    e = b.find(b"endstream", s)
    raw = b[s:e].lstrip(b"\r\n").rstrip(b"\r\n")
    return zlib.decompress(raw) if b"/FlateDecode" in b else raw


def parse_cmap(text: str) -> dict[int, str]:
    m: dict[int, str] = {}
    for block in re.findall(r"beginbfchar(.*?)endbfchar", text, re.S):
        for k, v in re.findall(r"<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>", block):
            m[int(k, 16)] = bytes.fromhex(v).decode("utf-16-be")
    for block in re.findall(r"beginbfrange(.*?)endbfrange", text, re.S):
        for a, b, v in re.findall(
            r"<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>", block
        ):
            s_i, e_i, v_i = int(a, 16), int(b, 16), int(v, 16)
            for idx, code in enumerate(range(s_i, e_i + 1)):
                m[code] = chr(v_i + idx)
    return m


def extract_kanji_list() -> list[dict]:
    data = PDF_PATH.read_bytes()
    objs = {
        int(oid): body
        for oid, body in re.findall(rb"(\d+)\s+0\s+obj\b(.*?)endobj", data, re.S)
    }

    cmaps: dict[str, dict[int, str]] = {}
    for fname, foid in [("F1", 11), ("F2", 19), ("F3", 39)]:
        tu = int(re.search(rb"/ToUnicode\s+(\d+)\s+0\s+R", objs[foid]).group(1))
        cmaps[fname] = parse_cmap(get_stream(objs, tu).decode("latin1"))

    pages = [
        oid for oid, b in sorted(objs.items()) if re.search(rb"/Type\s*/Page\b", b)
    ]

    entries: list[dict] = []
    for p_idx, poid in enumerate(pages, 1):
        m = re.search(rb"/Contents\s+(?:\[\s*)?(\d+)\s+0\s+R", objs[poid])
        if not m:
            continue
        coid = int(m.group(1))
        stream = get_stream(objs, coid).decode("latin1")
        cur_font = "F1"
        cur_x, cur_y = 0.0, 0.0
        items = []
        for tok in re.finditer(
            r"/(F\d+)\s+[\d.]+\s+Tf|1\s+0\s+[\d.-]+\s+-1\s+([\d.]+)\s+([\d.]+)\s+Tm|\[(.*?)\]\s*TJ",
            stream,
            re.S,
        ):
            if tok.group(1):
                cur_font = tok.group(1)
            elif tok.group(2):
                cur_x, cur_y = float(tok.group(2)), float(tok.group(3))
            elif tok.group(4) is not None:
                txt = "".join(
                    cmaps[cur_font].get(int(h, 16), "")
                    for h in re.findall(r"<([0-9A-Fa-f]+)>", tok.group(4))
                )
                items.append((cur_y, cur_x, txt))

        items.sort()
        lines: list[str] = []
        cur_line: list[str] = []
        last_y = None
        for y, _x, txt in items:
            if last_y is None or abs(y - last_y) > 5:
                if cur_line:
                    lines.append(" ".join(cur_line))
                cur_line = [txt]
                last_y = y
            else:
                cur_line.append(txt)
        if cur_line:
            lines.append(" ".join(cur_line))

        for line in lines:
            page_m = re.search(r"p(\d+)", line)
            book_page = int(page_m.group(1)) if page_m else None
            for idx_str, ch in re.findall(r"(\d+)\.\s*([^\s\d.,`]+)", line):
                entries.append(
                    {
                        "soumatome_index": int(idx_str),
                        "kanji": ch,
                        "soumatome_page": book_page,
                        "pdf_page": p_idx,
                    }
                )

    entries.sort(key=lambda x: x["soumatome_index"])
    return entries


def main():
    OUT_PATH.parent.mkdir(parents=True, exist_ok=True)
    entries = extract_kanji_list()
    OUT_PATH.write_text(
        json.dumps(entries, ensure_ascii=False, indent=2), encoding="utf-8"
    )
    print(f"Extracted {len(entries)} Soumatome N3 Kanji to {OUT_PATH}")


if __name__ == "__main__":
    main()
