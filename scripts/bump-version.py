#!/usr/bin/env python3
"""Synchronize or validate KotoJP versions across release.config.json, Rust crates, and Android."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import sys


REPO_ROOT = Path(__file__).resolve().parent.parent
RELEASE_CFG = REPO_ROOT / "release.config.json"
CORE_CARGO_TOML = REPO_ROOT / "kotojp-core" / "Cargo.toml"
UI_CARGO_TOML = REPO_ROOT / "kotojp-ui" / "Cargo.toml"
CARGO_TOML = REPO_ROOT / "apppc-rs" / "Cargo.toml"
ANDROID_GRADLE = REPO_ROOT / "appandroid-kt" / "app" / "build.gradle.kts"

SEMVER_RE = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")


def parse_semver(v: str) -> tuple[int, int, int]:
    m = SEMVER_RE.match(v.strip())
    if not m:
        raise ValueError(f"Invalid semantic version '{v}' (expected MAJOR.MINOR.PATCH)")
    return int(m.group(1)), int(m.group(2)), int(m.group(3))


def _read_cargo_ver(path: Path) -> str:
    m = re.search(r'^version\s*=\s*"([^"]+)"', path.read_text(encoding="utf-8"), re.MULTILINE)
    if not m:
        raise ValueError(f"Could not find version in {path}")
    return m.group(1)


def read_versions() -> dict[str, str | int]:
    cfg = json.loads(RELEASE_CFG.read_text(encoding="utf-8"))
    gradle_txt = ANDROID_GRADLE.read_text(encoding="utf-8")
    vc_m = re.search(r"^\s*versionCode\s*=\s*(\d+)", gradle_txt, re.MULTILINE)
    vn_m = re.search(r'^\s*versionName\s*=\s*"([^"]+)"', gradle_txt, re.MULTILINE)
    if not vc_m or not vn_m:
        raise ValueError("Could not find versionCode/versionName in build.gradle.kts")

    return {
        "config_version": str(cfg.get("version", "")),
        "config_android_code": int(cfg.get("android_version_code", 0)),
        "config_pubkey": str(cfg.get("update_public_key_ed25519", "")),
        "config_repo": str(cfg.get("github_repo", "")),
        "core_version": _read_cargo_ver(CORE_CARGO_TOML),
        "ui_version": _read_cargo_ver(UI_CARGO_TOML),
        "cargo_version": _read_cargo_ver(CARGO_TOML),
        "android_version": vn_m.group(1),
        "android_code": int(vc_m.group(1)),
    }


def check_sync(tag: str | None = None) -> int:
    info = read_versions()
    versions = {
        "release.config.json": info["config_version"],
        "kotojp-core/Cargo.toml": info["core_version"],
        "kotojp-ui/Cargo.toml": info["ui_version"],
        "apppc-rs/Cargo.toml": info["cargo_version"],
        "build.gradle.kts": info["android_version"],
    }
    errors: list[str] = []
    unique_versions = set(versions.values())
    if len(unique_versions) != 1:
        errors.append(f"Version mismatch across manifests: {versions}")

    if info["config_android_code"] != info["android_code"]:
        errors.append(
            f"android_version_code mismatch: release.config.json={info['config_android_code']} "
            f"vs build.gradle.kts={info['android_code']}"
        )

    if not str(info["config_pubkey"]).strip():
        errors.append("update_public_key_ed25519 is empty in release.config.json")

    if not str(info["config_repo"]).strip() or "/" not in str(info["config_repo"]):
        errors.append(f"Invalid github_repo in release.config.json: {info['config_repo']}")

    if tag:
        clean_tag = tag.strip().lstrip("vV")
        if clean_tag != info["config_version"]:
            errors.append(
                f"Git tag '{tag}' does not match project version '{info['config_version']}'"
            )

    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1

    print(
        f"[OK] All manifests synchronized: v{info['config_version']} "
        f"(android versionCode={info['android_code']}, repo={info['config_repo']})"
    )
    return 0


def apply_version(new_version: str, new_code: int) -> None:
    parse_semver(new_version)

    cfg = json.loads(RELEASE_CFG.read_text(encoding="utf-8"))
    cfg["version"] = new_version
    cfg["android_version_code"] = new_code
    RELEASE_CFG.write_text(
        json.dumps(cfg, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n"
    )

    for toml_path in (CORE_CARGO_TOML, UI_CARGO_TOML, CARGO_TOML):
        cargo_txt = toml_path.read_text(encoding="utf-8")
        cargo_txt = re.sub(
            r'^(version\s*=\s*)"[^"]+"',
            rf'\g<1>"{new_version}"',
            cargo_txt,
            count=1,
            flags=re.MULTILINE,
        )
        toml_path.write_text(cargo_txt, encoding="utf-8", newline="\n")

    gradle_txt = ANDROID_GRADLE.read_text(encoding="utf-8")
    gradle_txt = re.sub(
        r"^(\s*versionCode\s*=\s*)\d+",
        rf"\g<1>{new_code}",
        gradle_txt,
        count=1,
        flags=re.MULTILINE,
    )
    gradle_txt = re.sub(
        r'^(\s*versionName\s*=\s*)"[^"]+"',
        rf'\g<1>"{new_version}"',
        gradle_txt,
        count=1,
        flags=re.MULTILINE,
    )
    ANDROID_GRADLE.write_text(gradle_txt, encoding="utf-8", newline="\n")


def main() -> int:
    parser = argparse.ArgumentParser(description="KotoJP version manager & CI validator")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true", help="Verify all files match")
    group.add_argument("--version", help="Set explicit SemVer (e.g. 2.4.1)")
    group.add_argument("--patch", action="store_true", help="Bump patch version")
    group.add_argument("--minor", action="store_true", help="Bump minor version")
    parser.add_argument("--tag", help="Optional git tag (vX.Y.Z) to validate with --check")
    parser.add_argument(
        "--android-code",
        type=int,
        default=None,
        help="Explicit Android versionCode (default: current + 1)",
    )
    args = parser.parse_args()

    if args.check:
        return check_sync(args.tag)

    info = read_versions()
    major, minor, patch = parse_semver(str(info["config_version"]))
    if args.patch:
        new_version = f"{major}.{minor}.{patch + 1}"
    elif args.minor:
        new_version = f"{major}.{minor + 1}.0"
    else:
        parse_semver(args.version)
        new_version = args.version.strip()

    new_code = (
        args.android_code
        if args.android_code is not None
        else int(info["android_code"]) + 1
    )
    apply_version(new_version, new_code)
    print(f"[OK] Bumped KotoJP to v{new_version} (android versionCode={new_code})")
    return check_sync()


if __name__ == "__main__":
    raise SystemExit(main())
