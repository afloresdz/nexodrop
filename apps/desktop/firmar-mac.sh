#!/usr/bin/env bash
# Cambia la firma ad hoc de la app de Mac por una fija, para que macOS la reconozca entre versiones y no olvide sus permisos.
# La clave llega en FIRMA y se crea como dice docs/FIRMA.md. Sin ella se ensaya con una de usar y tirar y el .dmg no se toca.
# Es para las máquinas de GitHub, que se destruyen al acabar: no borra sus archivos temporales. La clave no se escribe sin cifrar.
set -euo pipefail
dmg=$1
aqui=$(cd "$(dirname "$0")" && pwd)
esperada=$aqui/firma.sha256
app=NexoDrop.app
tmp=$(mktemp -d)
llavero=$tmp/firma.keychain-db

soltar() {
  for _ in 1 2 3 4 5; do hdiutil detach "$1" -quiet 2> /dev/null && return; sleep 2; done
  hdiutil detach "$1" -force -quiet
}
trap 'security delete-keychain "$llavero" 2> /dev/null || true' EXIT

ensayo=
if [ -z "${FIRMA:-}" ]; then
  case "${GITHUB_REF:-}" in
    refs/tags/*)
      # Quien ya tenga la app con la firma fija perdería los permisos.
      echo "::error::Falta el secreto FIRMA_MAC."
      exit 1 ;;
  esac
  ensayo=si
  # La orden de la guía, tal cual: así se comprueba también ella.
  mkdir "$tmp/casa"
  HOME=$tmp/casa bash -c "$(grep -F 'test ! -e nexodrop-firma-mac.pem' "$aqui/../../docs/FIRMA.md")"
  FIRMA=$(cat "$tmp/casa/nexodrop-firma-mac.pem")
fi
export -n FIRMA

openssl=/usr/bin/openssl # el del sistema crea el .p12 como lo espera el llavero
$openssl x509 -out "$tmp/cert.pem" <<< "$FIRMA" ||
  { echo "::error::FIRMA_MAC no trae el certificado: hay que pegar el archivo entero."; exit 1; }
$openssl rsa -noout <<< "$FIRMA" ||
  { echo "::error::FIRMA_MAC no trae la clave: hay que pegar el archivo entero."; exit 1; }
$openssl x509 -in "$tmp/cert.pem" -noout -text | grep "Code Signing" > /dev/null ||
  { echo "::error::Este certificado no es para firmar programas. ¿Es el de Android?"; exit 1; }
huella=$($openssl x509 -in "$tmp/cert.pem" -outform DER | shasum -a 256 | cut -d' ' -f1)
sha1=$($openssl x509 -in "$tmp/cert.pem" -outform DER | shasum -a 1 | cut -d' ' -f1)
if [ -z "$ensayo" ] && [ "$(tr -d '[:space:]' < "$esperada")" != "$huella" ]; then
  echo "::error::Esta clave no es la de las versiones anteriores. Su huella es $huella"
  exit 1
fi

paso=$($openssl rand -hex 24)
$openssl pkcs12 -export -out "$tmp/cifrada.p12" -name NexoDrop -passout "pass:$paso" <<< "$FIRMA"
unset FIRMA
security create-keychain -p "$paso" "$llavero"
security set-keychain-settings "$llavero"
security unlock-keychain -p "$paso" "$llavero"
security import "$tmp/cifrada.p12" -k "$llavero" -P "$paso" -T /usr/bin/codesign > /dev/null
security set-key-partition-list -S apple-tool:,apple: -s -k "$paso" "$llavero" > /dev/null
# codesign solo mira en los llaveros de la lista del usuario. Al borrar este, sale también de la lista.
lista=()
while IFS= read -r uno; do lista+=("$uno"); done < <(security list-keychains -d user | sed -E 's/^ *"(.*)"$/\1/')
security list-keychains -d user -s "$llavero" ${lista[@]+"${lista[@]}"}
security find-identity -p codesigning "$llavero"
unset paso

# Se firma dentro de una copia del .dmg que se puede escribir: conserva el fondo y la posición de los iconos.
hdiutil convert "$dmg" -format UDRW -o "$tmp/rw.dmg" -quiet
hdiutil resize -size 80m "$tmp/rw.dmg"
hdiutil attach "$tmp/rw.dmg" -nobrowse -noautoopen -mountpoint "$tmp/rw" -quiet
programa=$tmp/rw/$app
id=$(defaults read "$programa/Contents/Info" CFBundleIdentifier)
# Lo que macOS recordará de la app: su nombre y esta clave, no el contenido de cada versión.
quien="identifier \"$id\" and certificate leaf = H\"$sha1\""
opciones=()
if codesign -dv "$programa" 2>&1 | grep "flags=.*runtime" > /dev/null; then opciones=(--options runtime); fi
# La extensión del menú Compartir va dentro y se firma antes. macOS no la carga sin su encierro, que Tauri le quita al firmar.
codesign --force --sign "$sha1" --keychain "$llavero" --timestamp=none --entitlements "$aqui/compartir/mac/permisos.entitlements" \
  "$programa/Contents/PlugIns/Compartir.appex"
codesign --force --sign "$sha1" --keychain "$llavero" --timestamp=none --preserve-metadata=entitlements \
  -r="designated => $quien" ${opciones[@]+"${opciones[@]}"} "$programa"
# Desde aquí ya no hace falta la clave, y más abajo se ejecuta la app.
security delete-keychain "$llavero"
soltar "$tmp/rw"
hdiutil convert "$tmp/rw.dmg" -format UDZO -imagekey zlib-level=9 -o "$tmp/firmado.dmg" -quiet

# Se comprueba lo que se va a repartir, y que el sistema lo deja arrancar.
hdiutil attach "$tmp/firmado.dmg" -readonly -nobrowse -noautoopen -mountpoint "$tmp/ro" -quiet
programa=$tmp/ro/$app
ls -A "$tmp/ro"
codesign --verify --deep --strict -R="$quien" "$programa"
codesign -dvv -r- "$programa" 2>&1 | grep -E "^(CodeDirectory|Authority|# designated|designated)"
codesign -d -r- "$programa" 2>&1 | grep -F "designated => $quien" > /dev/null ||
  { echo "::error::La identidad no es la esperada."; exit 1; }
codesign -d --entitlements - --xml "$programa/Contents/PlugIns/Compartir.appex" 2> /dev/null | grep -F com.apple.security.app-sandbox > /dev/null ||
  { echo "::error::La extensión del menú Compartir ha perdido su encierro."; exit 1; }
mkdir "$tmp/prueba"
ejecutable=$(defaults read "$programa/Contents/Info" CFBundleExecutable)
HOME=$tmp/prueba "$programa/Contents/MacOS/$ejecutable" > "$tmp/salida.txt" 2>&1 &
pid=$!
sleep 6
kill "$pid" 2> /dev/null || { echo "::error::La app firmada no arranca."; cat "$tmp/salida.txt"; exit 1; }
wait "$pid" 2> /dev/null || true
soltar "$tmp/ro"

if [ -n "$ensayo" ]; then
  echo "::warning::Sin FIRMA_MAC: ensayo correcto con una clave de usar y tirar. El .dmg se queda con la firma ad hoc."
else
  cp "$tmp/firmado.dmg" "$dmg"
  echo "Firmado. Huella SHA-256: $huella"
fi
