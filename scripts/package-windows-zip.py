#!/usr/bin/env python3
"""Package KotoJP Windows desktop release into a clean portable KotoJP-windows-x64.zip."""

from __future__ import annotations

import argparse
from pathlib import Path
import sys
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


def build_quick_guide(version: str) -> str:
    return f"""============================================================
  KotoJP v{version} - Ung dung hoc tieng Nhat & Kanji Offline
============================================================

1. CACH MO UNG DUNG (PORTABLE - KHONG CAN CAI DAT)
   - Giai nen toan bo thu muc "KotoJP" ra Desktop, Documents hoac o D:\\.
   - Nhap dup chuot vao file "KotoJP.exe" de mo app ngay.
   - Luu y: Nen giai nen ca thu muc KotoJP (khong keo le file KotoJP.exe ra ngoai)
     de du lieu hoc tap duoc luu gon trong thu muc "kotojp_data" ben canh app.

2. DU LIEU & SAO LUU
   - Tien do FSRS, danh sach Yeu thich va lich su on tap duoc luu tu dong
     trong thu muc "kotojp_data\\kotojp.db" ngay canh KotoJP.exe.
   - Co the sao luu thu cong thanh file .kotojp tai tab Thong ke -> Sao luu tien do.

3. DONG BO WI-FI GIUA PC VA DIEN THOAI ANDROID
   - Ca 2 thiet bi dung chung 1 mang Wi-Fi.
   - Tren PC vao tab Thong ke -> bam "Bat ket noi Wi-Fi" (hoac nhap IP tu dien thoai).
   - Neu Windows Firewall chan ket noi tu dien thoai vao PC, bam chuot phai vao
     file "open-lan-sync-firewall.ps1" -> "Run with PowerShell" de mo cong 47890.

4. CAP NHAT PHIEN BAN MOI
   - Tai tab Thong ke -> bam "Kiem tra cap nhat". App tu dong tai ban moi,
     xac thuc chu ky so Ed25519 + SHA-256 va tu cap nhat ma van giu nguyen
     toan bo du lieu trong thu muc "kotojp_data".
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
    firewall_src = REPO_ROOT / "scripts" / "open-lan-sync-firewall.ps1"

    added: list[str] = []
    # Fixed timestamp keeps local & CI ZIP archives tidy and reproducible.
    fixed_time = (2026, 12, 16, 0, 0, 0)

    def write_bytes(zf: zipfile.ZipFile, arcname: str, data: bytes, external_attr: int = 0o644 << 16) -> None:
        zi = zipfile.ZipInfo(filename=arcname, date_time=fixed_time)
        zi.compress_type = zipfile.ZIP_DEFLATED
        zi.external_attr = external_attr
        zf.writestr(zi, data, compress_type=zipfile.ZIP_DEFLATED)
        added.append(arcname)

    with zipfile.ZipFile(out_zip, mode="w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        write_bytes(zf, "KotoJP/KotoJP.exe", exe_path.read_bytes(), external_attr=0o755 << 16)
        write_bytes(zf, "KotoJP/HuongDanSuDung.txt", build_quick_guide(version).encode("utf-8"))

        if firewall_src.is_file():
            write_bytes(zf, "KotoJP/open-lan-sync-firewall.ps1", firewall_src.read_bytes())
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
        entries = package_windows_zip(exe_path=dummy_exe, out_zip=out_zip, version="2.7.0")
        assert "KotoJP/KotoJP.exe" in entries
        assert "KotoJP/HuongDanSuDung.txt" in entries
        assert "KotoJP/LICENSE.txt" in entries
        print(f"[PASS] package-windows-zip self-test OK ({len(entries)} entries)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Create portable KotoJP Windows x64 ZIP package")
    parser.add_argument("--exe", type=Path, help="Path to compiled kotojp-desktop.exe / KotoJP.exe")
    parser.add_argument("--out", type=Path, help="Output .zip path")
    parser.add_argument("--version", default="2.7.0", help="App SemVer string (without v prefix)")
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
