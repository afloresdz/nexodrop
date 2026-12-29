#!/usr/bin/env bash
# EXPERIMENTO: ¿acepta macOS una extensión de Compartir firmada con una clave propia?
set -uo pipefail
cd "$(dirname "$0")/.."; raiz=$PWD/../../..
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
  mkdir "$t/casa"; HOME=$t/casa bash -c "$(grep -F 'test ! -e nexodrop-firma-mac.pem' $raiz/docs/FIRMA.md)" 2> /dev/null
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
pluginkit -e use -i $id.compartir; sleep 1
printf '\x89PNG' > "$HOME/Desktop/una foto.png"; mkdir -p "$HOME/Downloads/una carpeta"; echo x > "$HOME/Downloads/una carpeta/x"
prueba() { echo "-- $1"; "$t/origen" "$1"; sleep 2; }
todo() { prueba "$HOME/Documents/prueba compartir.txt"; prueba "$HOME/Desktop/una foto.png"; prueba "$HOME/Downloads/una carpeta"; prueba "https://example.com/a?b=c"; }
echo "== abierta, sin tipos de documento"; todo
echo "== lo que ha recibido"; cat /tmp/recibido.log; rm /tmp/recibido.log
pkill -x NexoDrop; sleep 1
plutil -insert CFBundleDocumentTypes -json '[{"CFBundleTypeName":"Archivo","CFBundleTypeRole":"Viewer","LSHandlerRank":"None","LSItemContentTypes":["public.item","public.folder"]}]' "$app/Contents/Info.plist"
[ "$1" = propia ] && firmar "$(security find-identity -p codesigning "$k" | grep -oE '[0-9A-F]{40}' | head -1)" || firmar -
rm -rf /Applications/NexoDrop.app; ditto "$app" /Applications/NexoDrop.app
open -g /Applications/NexoDrop.app; sleep 5; pluginkit -mA -i $id.compartir
echo "== abierta, con tipos de documento"; todo
echo "== cerrada, con tipos de documento"; pkill -x NexoDrop; sleep 1; prueba "$HOME/Documents/prueba compartir.txt"
echo "== lo que ha recibido"; cat /tmp/recibido.log
echo "== permisos concedidos"; xattr -l "$HOME/Documents/prueba compartir.txt"
echo "== lo que cuenta la extensión"; log show --last 3m --style compact --predicate 'process == "Compartir" AND eventMessage CONTAINS "EXPERIMENTO" OR (process == "Compartir" AND (eventMessage CONTAINS "deny" OR eventMessage CONTAINS "abre")) OR (eventMessage CONTAINS "Sandbox: Compartir")' 2> /dev/null | cut -c1-700 | tail -90
