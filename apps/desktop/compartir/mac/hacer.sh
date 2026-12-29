#!/usr/bin/env bash
# Compila la extensión de Compartir del Mac, para los dos procesadores: hacer.sh <versión> <destino.appex>
set -euo pipefail
version=$1 destino=$2
aqui=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$destino/Contents/MacOS" "$destino/Contents/Resources"
xcrun clang -arch arm64 -arch x86_64 -mmacosx-version-min=13.0 -Os -fobjc-arc -fapplication-extension -Wall -Werror \
  -framework AppKit -framework UniformTypeIdentifiers -e _NSExtensionMain "$aqui/Compartir.m" -o "$destino/Contents/MacOS/Compartir"
cp "$aqui/Info.plist" "$destino/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$version" "$destino/Contents/Info.plist"
plutil -replace CFBundleVersion -string "$version" "$destino/Contents/Info.plist"
cp "$aqui/../../src-tauri/icons/icon.icns" "$destino/Contents/Resources/"
# macOS no carga extensiones sin firma ni sin encierro. La definitiva se pone después, con la de la app.
codesign --force --sign - --entitlements "$aqui/permisos.entitlements" --timestamp=none "$destino"
