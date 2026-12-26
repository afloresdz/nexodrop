#!/usr/bin/env bash
# Escribe la lista firmada que miran las apps para actualizarse. La clave llega en FIRMA: es la misma de la app de Mac.
# Uso: lista.sh <versión> <carpeta con los instaladores>
set -euo pipefail
version=$1 carpeta=$2
aqui=$(cd "$(dirname "$0")" && pwd)

if [ -z "${FIRMA:-}" ]; then
  if grep -q "BEGIN CERTIFICATE" "$aqui/firma.pem"; then echo "::error::Falta el secreto FIRMA_MAC."; exit 1; fi
  echo "::warning::Sin FIRMA_MAC, las apps no se enterarán solas de esta versión."
  exit 0
fi
export -n FIRMA
# Las apps solo se fían de la clave que ya llevan dentro.
if [ "$(openssl x509 <<< "$FIRMA")" != "$(openssl x509 -in "$aqui/firma.pem")" ]; then
  echo "::error::FIRMA_MAC no es la clave de apps/desktop/firma.pem."
  exit 1
fi

archivos=
for f in "$carpeta"/NexoDrop-*; do
  if [ "${f##*/}" = NexoDrop-version.txt ]; then continue; fi
  huella=$(openssl dgst -sha256 -r "$f" | cut -d' ' -f1)
  archivos+="${archivos:+,}\"${f##*/}\":{\"size\":$(wc -c < "$f" | tr -d ' '),\"sha256\":\"$huella\"}"
done
lista="{\"app\":\"NexoDrop\",\"version\":\"$version\",\"files\":{$archivos}}"
firma=$(printf '%s' "$lista" | openssl dgst -sha256 -sign <(printf '%s\n' "$FIRMA") | od -An -v -tx1 | tr -d ' \n')
printf '%s\n%s' "$firma" "$lista" > "$carpeta/NexoDrop-version.txt"
openssl dgst -sha256 -verify <(openssl x509 -in "$aqui/firma.pem" -noout -pubkey) \
  -signature <(printf "$(sed 's/../\\x&/g' <<< "$firma")") <(printf '%s' "$lista")
echo "$lista"
