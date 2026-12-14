#!/usr/bin/env python3
"""Generate an Ed25519 keypair for KotoJP update manifest signing."""

from __future__ import annotations

import argparse
import base64
import json
import os
import sys
from pathlib import Path

from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey


REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_CONFIG = REPO_ROOT / "release.config.json"
DEFAULT_KEY_FILE = REPO_ROOT / "scripts" / ".update-signing.key"


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Generate Ed25519 keypair for KotoJP signed releases."
    )
    parser.add_argument(
        "--config",
        type=Path,
        default=DEFAULT_CONFIG,
        help="Path to release.config.json",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=DEFAULT_KEY_FILE,
        help="Path to write private key (base64 32-byte seed, gitignored)",
    )
    parser.add_argument(
        "--force",
        action="store_true",
        help="Overwrite existing private key file if present",
    )
    parser.add_argument(
        "--quiet",
        action="store_true",
        help="Minimal output without printing private key setup hints",
    )
    args = parser.parse_args()

    if args.output.exists() and not args.force:
        print(
            f"Private key already exists at {args.output}. Use --force to overwrite.",
            file=sys.stderr,
        )
        return 1

    if not args.config.exists():
        print(f"Config file not found: {args.config}", file=sys.stderr)
        return 1

    private_key = Ed25519PrivateKey.generate()
    private_raw = private_key.private_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PrivateFormat.Raw,
        encryption_algorithm=serialization.NoEncryption(),
    )
    public_raw = private_key.public_key().public_bytes(
        encoding=serialization.Encoding.Raw,
        format=serialization.PublicFormat.Raw,
    )

    priv_b64 = base64.b64encode(private_raw).decode("ascii")
    pub_b64 = base64.b64encode(public_raw).decode("ascii")

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(priv_b64 + "\n", encoding="utf-8")
    try:
        os.chmod(args.output, 0o600)
    except OSError:
        pass

    config_data = json.loads(args.config.read_text(encoding="utf-8"))
    config_data["update_public_key_ed25519"] = pub_b64
    args.config.write_text(
        json.dumps(config_data, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )

    print(f"Updated public key in {args.config}")
    print(f"Public key (Ed25519 base64): {pub_b64}")
    print(f"Private key saved (gitignored): {args.output}")
    if not args.quiet:
        print("\nNext step:")
        print(
            "  Copy the contents of scripts/.update-signing.key into GitHub Actions Secret "
            "'UPDATE_SIGNING_PRIVATE_KEY' (never commit the key file)."
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
