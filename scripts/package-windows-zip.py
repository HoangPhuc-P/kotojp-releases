#!/usr/bin/env python3
"""Package KotoJP Windows desktop release into a clean portable KotoJP-windows-x64.zip."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import tempfile
import zipfile


REPO_ROOT = Path(__file__).resolve().parent.parent

MIT_FALLBACK_LICENSE = """MIT License

Copyright (c) KotoJP Contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.
"""


def default_version() -> str:
    cfg = REPO_ROOT / "release.config.json"
    if cfg.is_file():
        return str(json.loads(cfg.read_text(encoding="utf-8")).get("version", "4.0.0"))
    return "4.0.0"


def build_quick_guide(version: str) -> str:
    return f"""============================================================
  KotoJP v{version} - Tu dien & Hoc tu vung JLPT N3 Offline
============================================================

1. CACH MO UNG DUNG (PORTABLE - KHONG CAN CAI DAT)
   - Giai nen toan bo thu muc "KotoJP" ra Desktop, Documents hoac o D:\\.
   - Nhap dup chuot vao file "KotoJP.exe" de mo app ngay.
   - Nen giu nguyen thu muc KotoJP de du lieu hoc tap duoc luu gon
     trong thu muc "kotojp_data" ben canh KotoJP.exe.

2. 5 MAN HINH HOC TAP TOI GIAN (OFFLINE 100%)
   - Hom nay:  Muc tieu ngay, chuoi ngay hoc, bai hoc de xuat va nut On ngay.
   - Tra cuu:  23.000 tu N5-N1 + 807 tu N3 + 2.136 Kanji Joyo. Tim bang
               Kanji, Kana, Romaji, Han Viet, tieng Viet khong dau, tieng Anh,
               Gairaigo; tu tach the, Pitch Accent, chia 10 the, + Them vao SRS.
               Phim tat: Ctrl+K (trong app) hoac Ctrl+Shift+J (toan he thong).
   - Luyen tap: The ghi nho thong minh (Hoan tac, ghi chu ca nhan, tu doc),
                Trac nghiem 4 che do, va Go dap an (live Romaji -> Hiragana).
   - Khoa hoc: Quan ly 20 bai tu vung N3 va bo "Tu cua toi" tu tu dien.
   - Thong ke: Bieu do 30 ngay, Du bao 14 ngay, Do chin the, Tu hay quen,
               Cai dat do ghi nho muc tieu (85%/90%/95%), Dong bo nhanh QR Code,
               Sao luu / Khoi phuc tep (.kotojp) va Cap nhat ung dung.

3. DONG BO NHANH WI-FI (QR CODE) & SAO LUU
   - Tai tab Thong ke -> "Dong bo nhanh (QR Code)" -> Tao ma QR tren PC,
     sau do mo KotoJP Android -> "Quet QR dong bo PC" (ma hoa AES-256-GCM).
   - Van co the dung "Sao luu" / "Khoi phuc" tep .kotojp de chuyen du lieu.

4. CAP NHAT PHIEN BAN MOI
   - Tai tab Thong ke -> bam "Kiem tra cap nhat". Ung dung tu tai,
     kiem tra an toan va cai dat ban moi ma van giu nguyen du lieu hoc tap.
"""


def package_windows_zip(*, exe_path: Path, out_zip: Path, version: str) -> list[str]:
    if not exe_path.is_file():
        raise FileNotFoundError(f"Windows executable not found: {exe_path}")

    magic = exe_path.read_bytes()[:2]
    if magic != b"MZ":
        raise ValueError(f"Expected valid Windows PE binary (MZ header), got {magic!r}")

    out_zip.parent.mkdir(parents=True, exist_ok=True)
    if out_zip.exists():
        out_zip.unlink()

    license_src = REPO_ROOT / "LICENSE"
    notices_src = REPO_ROOT / "THIRD_PARTY_NOTICES.md"

    added: list[str] = []
    fixed_time = (2026, 12, 26, 0, 0, 0)

    def write_bytes(zf: zipfile.ZipFile, arcname: str, data: bytes, external_attr: int = 0o644 << 16) -> None:
        zi = zipfile.ZipInfo(filename=arcname, date_time=fixed_time)
        zi.compress_type = zipfile.ZIP_DEFLATED
        zi.external_attr = external_attr
        zf.writestr(zi, data, compress_type=zipfile.ZIP_DEFLATED)
        added.append(arcname)

    with zipfile.ZipFile(out_zip, mode="w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        write_bytes(zf, "KotoJP/KotoJP.exe", exe_path.read_bytes(), external_attr=0o755 << 16)
        write_bytes(zf, "KotoJP/HuongDanSuDung.txt", build_quick_guide(version).encode("utf-8"))
        if license_src.is_file():
            write_bytes(zf, "KotoJP/LICENSE.txt", license_src.read_bytes())
        else:
            write_bytes(zf, "KotoJP/LICENSE.txt", MIT_FALLBACK_LICENSE.encode("utf-8"))
        if notices_src.is_file():
            write_bytes(zf, "KotoJP/THIRD_PARTY_NOTICES.txt", notices_src.read_bytes())

    with zipfile.ZipFile(out_zip, mode="r") as zf:
        bad = zf.testzip()
        if bad is not None:
            raise RuntimeError(f"ZIP integrity check failed on entry: {bad}")
        if "KotoJP/KotoJP.exe" not in zf.namelist():
            raise RuntimeError("ZIP output is missing KotoJP/KotoJP.exe")

    return added


def cmd_self_test() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        dummy_exe = tmp_dir / "kotojp-desktop.exe"
        dummy_exe.write_bytes(b"MZ" + b"\x00" * 62 + b"\x40\x00\x00\x00" + b"PE\0\0" + b"\x00" * 64)
        out_zip = tmp_dir / "KotoJP-windows-x64.zip"
        entries = package_windows_zip(exe_path=dummy_exe, out_zip=out_zip, version=default_version())
        assert "KotoJP/KotoJP.exe" in entries
        assert "KotoJP/HuongDanSuDung.txt" in entries
        assert "KotoJP/LICENSE.txt" in entries
        assert "KotoJP/open-lan-sync-firewall.ps1" not in entries
        print(f"[PASS] package-windows-zip self-test OK ({len(entries)} entries)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Create portable KotoJP Windows x64 ZIP package")
    parser.add_argument("--exe", type=Path, help="Path to compiled kotojp-desktop.exe / KotoJP.exe")
    parser.add_argument("--out", type=Path, help="Output .zip path")
    parser.add_argument("--version", default=default_version(), help="App SemVer string (without v prefix)")
    parser.add_argument("--self-test", action="store_true", help="Run packaging self-test")
    args = parser.parse_args()

    if args.self_test:
        return cmd_self_test()

    if not args.exe or not args.out:
        parser.error("--exe and --out are required unless --self-test is set")

    entries = package_windows_zip(exe_path=args.exe, out_zip=args.out, version=args.version)
    size_mb = args.out.stat().st_size / (1024.0 * 1024.0)
    print(f"[OK] Packaged {args.out} ({size_mb:.2f} MB):")
    for name in entries:
        print(f"  - {name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
