#!/usr/bin/env bash
# firma un archivo con la clave de SYNTONIC_UPDATE_SIGNING_KEY y comprueba la firma
# con la clave publica que lleva la app (asi nunca se publica algo que rechace)
set -euo pipefail

file=${1:?uso: sign.sh archivo}
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

printf '%s\n' "${SYNTONIC_UPDATE_SIGNING_KEY:?falta la clave de firma}" > "$work/key.pem"
openssl pkeyutl -sign -inkey "$work/key.pem" -rawin -in "$file" -out "$file.sig"

# la clave publica son 32 bytes en hexadecimal (openssl la pide envuelta en DER)
hex=$(tr -d '[:space:]' < "$root/assets/update-public-key.hex")
printf '302a300506032b6570032100%s' "$hex" | xxd -r -p > "$work/public.der"
openssl pkeyutl -verify -pubin -inkey "$work/public.der" -keyform DER -rawin \
  -in "$file" -sigfile "$file.sig"
