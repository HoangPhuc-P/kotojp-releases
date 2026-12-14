#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANDROID_DIR="$REPO_ROOT/appandroid-kt"
KEYSTORE_REL="${1:-keystore/kotojp-release.jks}"
KEYSTORE_PATH="$ANDROID_DIR/$KEYSTORE_REL"
PROPS_PATH="$ANDROID_DIR/keystore.properties"
ALIAS="${KEY_ALIAS:-kotojp}"

if [[ -f "$KEYSTORE_PATH" ]]; then
  echo "Error: Keystore already exists at $KEYSTORE_PATH" >&2
  exit 1
fi

PASSWORD="$(openssl rand -base64 24 | tr -dc 'A-Za-z0-9' | head -c 24)"
mkdir -p "$(dirname "$KEYSTORE_PATH")"

keytool -genkeypair -v \
  -keystore "$KEYSTORE_PATH" \
  -storetype PKCS12 \
  -storepass "$PASSWORD" \
  -alias "$ALIAS" \
  -keypass "$PASSWORD" \
  -keyalg RSA \
  -keysize 4096 \
  -validity 10000 \
  -dname "CN=KotoJP, OU=Mobile, O=KotoJP, L=Ho Chi Minh, C=VN"

cat > "$PROPS_PATH" <<EOF
storeFile=$KEYSTORE_REL
storePassword=$PASSWORD
keyAlias=$ALIAS
keyPassword=$PASSWORD
EOF

echo "Created $KEYSTORE_PATH and $PROPS_PATH (gitignored)."
keytool -list -v -keystore "$KEYSTORE_PATH" -storepass "$PASSWORD" -alias "$ALIAS" | grep -E "SHA1:|SHA256:"
