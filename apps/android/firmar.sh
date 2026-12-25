#!/usr/bin/env bash
# Cambia la firma de pruebas de un APK por la de verdad. La clave llega en FIRMA y se crea como dice docs/FIRMA.md.
set -euo pipefail
apk=$1
tools=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)

if [ -z "${FIRMA:-}" ]; then
  # Una versión publicada con la clave de pruebas se podría sustituir por una app falsa.
  case "${GITHUB_REF:-}" in
    refs/tags/*) echo "::error::Falta el secreto FIRMA_ANDROID: no se publica con la clave de pruebas."; exit 1 ;;
  esac
  echo "::warning::Sin FIRMA_ANDROID, el APK se queda con la firma de pruebas."
  exit 0
fi

umask 077
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
printf '%s\n' "$FIRMA" > "$tmp/todo.pem"
unset FIRMA
openssl pkcs8 -topk8 -nocrypt -outform DER -in "$tmp/todo.pem" -out "$tmp/clave.pk8" ||
  { echo "::error::FIRMA_ANDROID no trae la clave: hay que pegar el archivo entero."; exit 1; }
openssl x509 -in "$tmp/todo.pem" -out "$tmp/cert.pem" ||
  { echo "::error::FIRMA_ANDROID no trae el certificado: hay que pegar el archivo entero."; exit 1; }

# Con otra clave, quien tenga la app no podría actualizarla.
huella=$(openssl x509 -in "$tmp/cert.pem" -outform DER | sha256sum | cut -d' ' -f1)
esperada=$(dirname "$0")/firma.sha256
if [ -f "$esperada" ] && [ "$(tr -d '[:space:]' < "$esperada")" != "$huella" ]; then
  echo "::error::Esta clave no es la de las versiones anteriores ($huella)."
  exit 1
fi

"$tools/apksigner" sign --key "$tmp/clave.pk8" --cert "$tmp/cert.pem" --v4-signing-enabled false "$apk"
"$tools/apksigner" verify --print-certs "$apk" | grep "SHA-256 digest: $huella" > /dev/null
echo "Firmado. Huella SHA-256: $huella"
