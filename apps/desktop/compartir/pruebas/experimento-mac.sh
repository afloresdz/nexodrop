#!/usr/bin/env bash
# EXPERIMENTO: ¿acepta macOS una extensión de Compartir firmada con una clave propia?
set -uo pipefail
cd "$(dirname "$0")/.."
t=$(mktemp -d); app=$t/NexoDrop.app; id=app.nexo.desktop
sw_vers
mkdir -p "$app/Contents/MacOS" "$app/Contents/PlugIns"
clang -fobjc-arc -framework AppKit pruebas/anfitrion.m -o "$app/Contents/MacOS/NexoDrop" || exit 1
clang -fobjc-arc -framework AppKit pruebas/origen.m -o "$t/origen" || exit 1
cat > "$app/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>$id</string><key>CFBundleExecutable</key><string>NexoDrop</string><key>CFBundleName</key><string>NexoDrop</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>0.1.6</string><key>CFBundleVersion</key><string>0.1.6</string></dict></plist>
P
bash mac/hacer.sh 0.1.6 "$app/Contents/PlugIns/Compartir.appex" || exit 1
firmar() { codesign --force --sign "$1" --timestamp=none --entitlements mac/permisos.entitlements "$app/Contents/PlugIns/Compartir.appex" && codesign --force --sign "$1" --timestamp=none "$app" && codesign --verify --deep --strict "$app"; }
if [ "$1" = propia ]; then
  mkdir "$t/casa"; HOME=$t/casa bash -c "$(grep -F 'test ! -e nexodrop-firma-mac.pem' ../../docs/FIRMA.md)" 2> /dev/null
  /usr/bin/openssl pkcs12 -export -out "$t/c.p12" -passout pass:x -in "$t/casa/nexodrop-firma-mac.pem"
  k=$t/k.keychain-db; security create-keychain -p x "$k"; security unlock-keychain -p x "$k"; security import "$t/c.p12" -k "$k" -P x -T /usr/bin/codesign > /dev/null
  security set-key-partition-list -S apple-tool:,apple: -s -k x "$k" > /dev/null; security list-keychains -d user -s "$k" login.keychain-db
  firmar "$(security find-identity -p codesigning "$k" | grep -oE '[0-9A-F]{40}' | head -1)"
else firmar -; fi
codesign -dvv "$app/Contents/PlugIns/Compartir.appex" 2>&1 | grep -E "Identifier|Signature|Authority|flags"
ditto "$app" /Applications/NexoDrop.app
echo hola > "$HOME/Documents/prueba compartir.txt"
open -g /Applications/NexoDrop.app; sleep 6
echo "== registro"; pluginkit -mAvvv -i $id.compartir; pluginkit -mA -p com.apple.share-services
echo "== sin activarla"; "$t/origen" "$HOME/Documents/prueba compartir.txt"
echo "== activada"; pluginkit -e use -i $id.compartir; sleep 2; pluginkit -mA -i $id.compartir
for que in "$HOME/Documents/prueba compartir.txt" "https://example.com/a?b=c" "Un texto suelto"; do echo "-- $que"; "$t/origen" "$que"; sleep 2; done
echo "== sin NexoDrop abierta"; pkill -x NexoDrop; sleep 2
for que in "$HOME/Documents/prueba compartir.txt" "Otro texto"; do echo "-- $que"; "$t/origen" "$que"; sleep 3; pkill -x NexoDrop; sleep 1; done
echo "== lo que ha recibido"; cat /tmp/recibido.log
echo "== avisos del sistema"; log show --last 3m --style compact --predicate '(process == "pkd" OR process == "Compartir" OR eventMessage CONTAINS "app.nexo.desktop.compartir") AND NOT eventMessage CONTAINS "xpc_"' 2> /dev/null | cut -c1-260 | tail -60
