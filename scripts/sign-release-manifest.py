#!/usr/bin/env python3
"""Create, sign, and verify KotoJP release manifests and SHA256SUMS using Ed25519."""

from __future__ import annotations

import argparse
import base64
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import (
    Ed25519PrivateKey,
    Ed25519PublicKey,
)


REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_CONFIG = REPO_ROOT / "release.config.json"


def sha256_file(path: Path) -> tuple[int, str]:
    h = hashlib.sha256()
    total = 0
    with path.open("rb") as f:
        while True:
            chunk = f.read(65536)
            if not chunk:
                break
            total += len(chunk)
            h.update(chunk)
    return total, h.hexdigest().lower()


def load_private_key(b64_text: str) -> Ed25519PrivateKey:
    raw = base64.b64decode(b64_text.strip(), validate=True)
    if len(raw) != 32:
        raise ValueError(f"Expected 32-byte Ed25519 private key, got {len(raw)} bytes")
    return Ed25519PrivateKey.from_private_bytes(raw)


def load_public_key(b64_text: str) -> Ed25519PublicKey:
    raw = base64.b64decode(b64_text.strip(), validate=True)
    if len(raw) != 32:
        raise ValueError(f"Expected 32-byte Ed25519 public key, got {len(raw)} bytes")
    return Ed25519PublicKey.from_public_bytes(raw)


def sign_bytes(private_key: Ed25519PrivateKey, payload: bytes) -> str:
    sig = private_key.sign(payload)
    return base64.b64encode(sig).decode("ascii") + "\n"


def verify_bytes(public_key: Ed25519PublicKey, payload: bytes, sig_b64: str) -> bool:
    try:
        sig = base64.b64decode(sig_b64.strip(), validate=True)
        if len(sig) != 64:
            return False
        public_key.verify(sig, payload)
        return True
    except (InvalidSignature, ValueError):
        return False


def resolve_public_key_b64(public_key_arg: str | None, config_path: Path) -> str:
    if public_key_arg:
        return public_key_arg.strip()
    if config_path.exists():
        cfg = json.loads(config_path.read_text(encoding="utf-8"))
        pk = str(cfg.get("update_public_key_ed25519", "")).strip()
        if pk:
            return pk
    raise ValueError("Public key not provided and missing from release.config.json")


def resolve_private_key_b64(
    private_key_env: str | None, private_key_file: Path | None
) -> str:
    if private_key_file is not None:
        return private_key_file.read_text(encoding="utf-8").strip()
    if private_key_env:
        val = os.environ.get(private_key_env, "").strip()
        if val:
            return val
    raise ValueError(
        "Private signing key not found (set --private-key-env or --private-key-file)"
    )


def build_manifest_and_sums(
    *,
    repo: str,
    version: str,
    tag: str,
    android_version_code: int,
    windows_file: Path | None,
    android_file: Path | None,
    release_notes: str,
    published_at: str | None = None,
) -> tuple[dict, list[tuple[str, str]]]:
    if not windows_file and not android_file:
        raise ValueError("At least one of --windows-file or --android-file must be provided")

    ts = published_at or datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    manifest: dict = {
        "schema_version": 1,
        "app": "KotoJP",
        "repo": repo,
        "version": version,
        "tag": tag,
        "published_at": ts,
        "release_notes": release_notes.strip(),
    }
    sums: list[tuple[str, str]] = []

    if windows_file is not None:
        if not windows_file.is_file():
            raise FileNotFoundError(f"Windows asset not found: {windows_file}")
        win_size, win_sha = sha256_file(windows_file)
        win_name = windows_file.name
        manifest["windows"] = {
            "filename": win_name,
            "size": win_size,
            "sha256": win_sha,
            "download_url": f"https://github.com/{repo}/releases/download/{tag}/{win_name}",
            "min_os": "Windows 10 x64",
        }
        sums.append((win_sha, win_name))

    if android_file is not None:
        if not android_file.is_file():
            raise FileNotFoundError(f"Android asset not found: {android_file}")
        and_size, and_sha = sha256_file(android_file)
        and_name = android_file.name
        manifest["android"] = {
            "filename": and_name,
            "version_code": android_version_code,
            "size": and_size,
            "sha256": and_sha,
            "download_url": f"https://github.com/{repo}/releases/download/{tag}/{and_name}",
            "min_sdk": 26,
            "supported_abis": ["arm64-v8a", "x86_64"],
        }
        sums.append((and_sha, and_name))

    return manifest, sums


def cmd_sign(args: argparse.Namespace) -> int:
    notes = args.release_notes or ""
    if args.release_notes_file is not None and args.release_notes_file.exists():
        notes = args.release_notes_file.read_text(encoding="utf-8")

    priv = load_private_key(
        resolve_private_key_b64(args.private_key_env, args.private_key_file)
    )
    pub = load_public_key(resolve_public_key_b64(args.public_key, args.config))

    expected_pub = priv.public_key().public_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PublicFormat.Raw,
    )
    actual_pub = pub.public_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PublicFormat.Raw,
    )
    if expected_pub != actual_pub:
        print(
            "ERROR: UPDATE_SIGNING_PRIVATE_KEY does not match update_public_key_ed25519 in release.config.json!",
            file=sys.stderr,
        )
        return 1

    manifest, sums = build_manifest_and_sums(
        repo=args.repo,
        version=args.version,
        tag=args.tag,
        android_version_code=args.android_version_code,
        windows_file=args.windows_file,
        android_file=args.android_file,
        release_notes=notes,
    )

    out_dir: Path = args.out_dir
    out_dir.mkdir(parents=True, exist_ok=True)

    manifest_path = out_dir / "manifest.json"
    manifest_sig_path = out_dir / "manifest.json.sig"
    sums_path = out_dir / "SHA256SUMS.txt"
    sums_sig_path = out_dir / "SHA256SUMS.txt.sig"

    manifest_bytes = (
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n"
    ).encode("utf-8")
    manifest_path.write_bytes(manifest_bytes)
    manifest_sig = sign_bytes(priv, manifest_bytes)
    manifest_sig_path.write_text(manifest_sig, encoding="utf-8")

    sums_lines = [f"{digest}  {fname}" for digest, fname in sums]
    sums_bytes = ("\n".join(sums_lines) + "\n").encode("utf-8")
    sums_path.write_bytes(sums_bytes)
    sums_sig = sign_bytes(priv, sums_bytes)
    sums_sig_path.write_text(sums_sig, encoding="utf-8")

    if not verify_bytes(pub, manifest_path.read_bytes(), manifest_sig_path.read_text(encoding="utf-8")):
        print("ERROR: Self-verification of manifest.json.sig failed!", file=sys.stderr)
        return 1
    if not verify_bytes(pub, sums_path.read_bytes(), sums_sig_path.read_text(encoding="utf-8")):
        print("ERROR: Self-verification of SHA256SUMS.txt.sig failed!", file=sys.stderr)
        return 1

    print(f"[OK] Signed manifest and checksums in {out_dir}")
    print(f"  - {manifest_path.name} ({len(manifest_bytes)} bytes) + {manifest_sig_path.name}")
    print(f"  - {sums_path.name} ({len(sums_bytes)} bytes) + {sums_sig_path.name}")
    return 0


def cmd_verify(args: argparse.Namespace) -> int:
    pub = load_public_key(resolve_public_key_b64(args.public_key, args.config))
    payload = args.manifest.read_bytes()
    sig_text = args.sig.read_text(encoding="utf-8")
    if not verify_bytes(pub, payload, sig_text):
        print(f"FAIL: Invalid Ed25519 signature for {args.manifest}", file=sys.stderr)
        return 1
    print(f"[OK] Verified Ed25519 signature for {args.manifest}")
    return 0


def cmd_self_test(_: argparse.Namespace) -> int:
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        priv = Ed25519PrivateKey.generate()
        pub = priv.public_key()
        priv_b64 = base64.b64encode(
            priv.private_bytes(
                serialization.Encoding.Raw,
                serialization.PrivateFormat.Raw,
                serialization.NoEncryption(),
            )
        ).decode("ascii")
        pub_b64 = base64.b64encode(
            pub.public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw)
        ).decode("ascii")

        win = tmp_dir / "KotoJP-windows-x64.zip"
        and_apk = tmp_dir / "KotoJP-android.apk"
        win.write_bytes(b"PK\x03\x04test-windows-zip-archive")
        and_apk.write_bytes(b"PK-test-android-apk")

        priv_file = tmp_dir / "test.key"
        priv_file.write_text(priv_b64, encoding="utf-8")

        out_dir = tmp_dir / "out"
        sign_args = argparse.Namespace(
            repo="HoangPhuc-P/kotojp-releases",
            version="2.4.0",
            tag="v2.4.0",
            android_version_code=6,
            windows_file=win,
            android_file=and_apk,
            release_notes="Test release notes",
            release_notes_file=None,
            private_key_env=None,
            private_key_file=priv_file,
            public_key=pub_b64,
            config=DEFAULT_CONFIG,
            out_dir=out_dir,
        )
        rc = cmd_sign(sign_args)
        if rc != 0:
            return rc

        manifest_bytes = (out_dir / "manifest.json").read_bytes()
        manifest_sig = (out_dir / "manifest.json.sig").read_text(encoding="utf-8")
        assert verify_bytes(pub, manifest_bytes, manifest_sig), "Valid signature failed"
        assert not verify_bytes(
            pub, manifest_bytes + b" ", manifest_sig
        ), "Tampered manifest accepted!"

        manifest_obj = json.loads(manifest_bytes.decode("utf-8"))
        assert manifest_obj["windows"]["sha256"] == hashlib.sha256(win.read_bytes()).hexdigest()
        assert manifest_obj["android"]["sha256"] == hashlib.sha256(and_apk.read_bytes()).hexdigest()
        print("[PASS] sign-release-manifest.py self-test passed!")
        return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="KotoJP release manifest signer/verifier")
    sub = parser.add_subparsers(dest="command", required=True)

    p_sign = sub.add_parser("sign", help="Generate and sign manifest.json & SHA256SUMS.txt")
    p_sign.add_argument("--repo", required=True)
    p_sign.add_argument("--version", required=True)
    p_sign.add_argument("--tag", required=True)
    p_sign.add_argument("--android-version-code", type=int, required=True)
    p_sign.add_argument("--windows-file", type=Path, default=None)
    p_sign.add_argument("--android-file", type=Path, default=None)
    p_sign.add_argument("--release-notes", default="")
    p_sign.add_argument("--release-notes-file", type=Path, default=None)
    p_sign.add_argument("--private-key-env", default="UPDATE_SIGNING_PRIVATE_KEY")
    p_sign.add_argument("--private-key-file", type=Path, default=None)
    p_sign.add_argument("--public-key", default=None)
    p_sign.add_argument("--config", type=Path, default=DEFAULT_CONFIG)
    p_sign.add_argument("--out-dir", type=Path, required=True)

    p_verify = sub.add_parser("verify", help="Verify detached Ed25519 signature")
    p_verify.add_argument("--manifest", type=Path, required=True)
    p_verify.add_argument("--sig", type=Path, required=True)
    p_verify.add_argument("--public-key", default=None)
    p_verify.add_argument("--config", type=Path, default=DEFAULT_CONFIG)

    sub.add_parser("self-test", help="Run built-in sign/verify self-test")

    args = parser.parse_args()
    if args.command == "sign":
        return cmd_sign(args)
    if args.command == "verify":
        return cmd_verify(args)
    if args.command == "self-test":
        return cmd_self_test(args)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
