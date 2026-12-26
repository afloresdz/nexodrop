#!/usr/bin/env bash
# Escribe la lista firmada que miran las apps para actualizarse. La clave llega en FIRMA: es la misma de la app de Mac.
# Uso: lista.sh <versión> <carpeta con los instaladores>
set -euo pipefail
version=$1 carpeta=$2
aqui=$(cd "$(dirname "$0")" && pwd)

if [ -z "${FIRMA:-}" ]; then
  case "${GITHUB_REF:-}" in refs/tags/*) echo "::error::Falta el secreto FIRMA_MAC."; exit 1 ;; esac
  echo "::warning::Sin FIRMA_MAC, las apps no se enterarán solas de esta versión."
  exit 0
fi
export -n FIRMA
hexadecimal() { od -An -v -tx1 | tr -d ' \n'; }
# Las apps solo se fían de la clave cuya huella ya llevan dentro.
if [ "$(openssl x509 -outform DER <<< "$FIRMA" | openssl dgst -sha256 -r | cut -d' ' -f1)" != "$(tr -d '[:space:]' < "$aqui/firma.sha256")" ]; then
  echo "::error::FIRMA_MAC no es la clave de apps/desktop/firma.sha256."
  exit 1
fi

archivos=
for f in "$carpeta"/NexoDrop-*; do
  if [ "${f##*/}" = NexoDrop-version.txt ]; then continue; fi
  huella=$(openssl dgst -sha256 -r "$f" | cut -d' ' -f1)
  archivos+="${archivos:+,}\"${f##*/}\":{\"size\":$(wc -c < "$f" | tr -d ' '),\"sha256\":\"$huella\"}"
done
lista="{\"app\":\"NexoDrop\",\"version\":\"$version\",\"files\":{$archivos}}"
firma=$(printf '%s' "$lista" | openssl dgst -sha256 -sign <(printf '%s\n' "$FIRMA") | hexadecimal)
printf '%s\n%s\n%s' "$(openssl x509 -outform DER <<< "$FIRMA" | hexadecimal)" "$firma" "$lista" > "$carpeta/NexoDrop-version.txt"
openssl dgst -sha256 -verify <(openssl x509 -noout -pubkey <<< "$FIRMA") \
  -signature <(printf "$(sed 's/../\\x&/g' <<< "$firma")") <(printf '%s' "$lista")
echo "$lista"
