#!/usr/bin/env bash
# Comprueba que la app se actualiza sola en el sistema donde corre. Lo usa actualizacion.yml, en máquinas de usar y tirar: cambia
# archivos del repositorio e instala la app.
#   encender     solo en Android: el móvil virtual, lo primero para saber pronto si no arranca
#   compilar     hace esta versión y una 9.9.9, y publica la segunda en una carpeta
#   actualizar   instala la primera y espera a que se convierta en la segunda
set -euo pipefail
cd "$(dirname "$0")/.."
sitio=http://127.0.0.1:8765
t=$RUNNER_TEMP
[ "$RUNNER_OS" = Windows ] && t=$(cygpath -u "$t")
t=$t/prueba
case $RUNNER_OS in
  macOS) archivo=NexoDrop-Mac.dmg ;;
  Windows) archivo=NexoDrop-Windows.exe ;;
  Linux) archivo=NexoDrop-Android.apk; PATH=$ANDROID_HOME/platform-tools:$PATH ;;
esac
nueva=$t/web/download/v9.9.9

cambiar() { # archivo, expresión de sed: tiene que cambiar algo
  sed -E "$2" "$1" > "$t/cambiado"
  if cmp -s "$1" "$t/cambiado"; then echo "::error::$1 no ha cambiado con $2"; exit 1; fi
  cat "$t/cambiado" > "$1"
}

hacer() { # versión, destino
  case $RUNNER_OS in
    macOS)
      (cd apps/desktop && npx tauri build --bundles dmg)
      cp target/release/bundle/dmg/*_"$1"_*.dmg "$2"
      FIRMA=$clave bash apps/desktop/firmar-mac.sh "$2" ;;
    Windows)
      (cd apps/desktop && npx tauri build --bundles nsis)
      cp target/release/bundle/nsis/*_"$1"_*.exe "$2" ;;
    Linux)
      (cd apps/android && JAVA_HOME=$JAVA_HOME_21_X64 ./gradlew --no-daemon -q -Pabis=x86_64 :app:assembleRelease)
      cp apps/android/app/build/outputs/apk/release/app-release.apk "$2" ;;
  esac
}

encender() {
  # Sin esto, uno crea el móvil en una carpeta y el otro lo busca en otra.
  export ANDROID_AVD_HOME=$t/moviles
  mkdir -p "$ANDROID_AVD_HOME"
  echo no | "$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager" create avd -n prueba -k "system-images;android-35;google_apis;x86_64" > /dev/null
  "$ANDROID_HOME/emulator/emulator" -avd prueba -no-window -no-audio -no-boot-anim -no-snapshot -gpu swiftshader_indirect > "$t/emulador.log" 2>&1 &
  for _ in $(seq 60); do
    if ! kill -0 $! 2> /dev/null; then break; fi
    if [ "$(timeout 10 adb shell getprop sys.boot_completed 2> /dev/null | tr -d '\r')" = 1 ]; then echo "Encendido"; return; fi
    sleep 4
  done
  echo "::error::El móvil virtual no arranca."
  tail -40 "$t/emulador.log"
  exit 1
}

compilar() {
  mkdir -p "$t/casa" "$t/web/latest/download" "$nueva"
  HOME=$t/casa bash -c "$(grep -F 'test ! -e nexodrop-firma-mac.pem' docs/FIRMA.md)" 2> /dev/null
  clave=$(cat "$t/casa/nexodrop-firma-mac.pem")
  openssl x509 -outform DER -in "$t/casa/nexodrop-firma-mac.pem" | openssl dgst -sha256 -r | cut -d' ' -f1 > apps/desktop/firma.sha256
  cambiar crates/nexo-core/src/update.rs "s|^(const RELEASES: &str = ).*|\\1\"$sitio\";|"
  cambiar apps/android/app/src/main/AndroidManifest.xml 's/(usesCleartextTraffic=)"false"/\1"true"/'

  version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
  hacer "$version" "$t/$archivo"
  cambiar Cargo.toml 's/^version = ".*"/version = "9.9.9"/'
  cambiar apps/desktop/src-tauri/tauri.conf.json 's/"version": ".*"/"version": "9.9.9"/'
  cambiar apps/android/app/build.gradle.kts 's/versionCode = .*/versionCode = 999/; s/versionName = .*/versionName = "9.9.9"/'
  cargo update --quiet --workspace
  hacer 9.9.9 "$nueva/$archivo"
  # En Windows, el openssl de Git que entiende las rutas de bash.
  PATH=/usr/bin:$PATH FIRMA=$clave bash apps/desktop/lista.sh 9.9.9 "$nueva"
  mv "$nueva/NexoDrop-version.txt" "$t/web/latest/download/"
}

instalar() {
  case $RUNNER_OS in
    macOS)
      mkdir -p "$t/disco"
      hdiutil attach "$t/$archivo" -readonly -nobrowse -noautoopen -quiet -mountpoint "$t/disco"
      ditto "$t/disco/NexoDrop.app" /Applications/NexoDrop.app
      hdiutil detach "$t/disco" -quiet
      codesign -d -r- /Applications/NexoDrop.app 2>&1 | grep designated > "$t/antes"
      open --env RUST_LOG=info --stdout "$t/app.log" --stderr "$t/app.log" /Applications/NexoDrop.app --args --oculto ;;
    Windows)
      powershell -Command "Start-Process -Wait '$(cygpath -w "$t/$archivo")' '/S'"
      RUST_LOG=info "$(cygpath -u "$LOCALAPPDATA")/NexoDrop/nexo-desktop.exe" --oculto > "$t/app.log" 2>&1 & ;;
    Linux)
      adb reverse tcp:8765 tcp:8765
      adb install "$t/$archivo"
      adb shell wm size 1080x2340
      adb shell wm density 420
      adb shell pm grant app.nexo.android android.permission.POST_NOTIFICATIONS
      adb shell am start -n app.nexo.android/app.nexo.ui.MainActivity
      sleep 15
      # Sin permiso para instalar, la encuentra y la deja en Ajustes.
      adb shell am start -n app.nexo.android/app.nexo.ui.MainActivity --es device ajustes
      sleep 25
      adb shell input swipe 500 1800 500 300 300
      sleep 2
      adb exec-out screencap -p > "$t/ajustes.png"
      if [ "$(puesta)" = 9.9.9 ]; then echo "::error::Se ha instalado sin permiso."; exit 1; fi
      # La persona lo da, y se va a otra cosa.
      adb shell appops set app.nexo.android REQUEST_INSTALL_PACKAGES allow
      adb shell input keyevent HOME ;;
  esac
}

puesta() { # la versión instalada
  case $RUNNER_OS in
    macOS) defaults read /Applications/NexoDrop.app/Contents/Info CFBundleShortVersionString ;;
    Windows) powershell -Command '(Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\NexoDrop").DisplayVersion' ;;
    Linux) adb shell dumpsys package app.nexo.android | sed -n 's/.*versionName=//p' | head -1 ;;
  esac | tr -d '\r'
}
abierta() {
  case $RUNNER_OS in
    macOS) pgrep -fl /Applications/NexoDrop.app/Contents/MacOS/ ;;
    Windows) powershell -Command 'Get-CimInstance Win32_Process | Where-Object Name -eq nexo-desktop.exe | ForEach-Object CommandLine' | grep . ;;
    Linux) adb shell pidof app.nexo.android ;;
  esac
}
contar() {
  echo "--- lo que ha pedido"; cat "$t/web.log" || true
  echo "--- la app"; tail -50 "$t/app.log" 2> /dev/null || true
  [ "$RUNNER_OS" = Linux ] || return 0
  echo "--- la red"; adb shell dumpsys connectivity | grep -E "Active default network|NetworkAgentInfo" | cut -c1-400 | head -8 || true
  echo "--- el sistema"; adb logcat -d | grep -iE "nexo|PackageInstaller" | grep -v artd | tail -60 || true
}

actualizar() {
  python=python3; [ "$RUNNER_OS" = Windows ] && python=python
  (cd "$t/web" && exec $python -m http.server 8765 --bind 127.0.0.1) > "$t/web.log" 2>&1 &
  instalar
  echo "Instalada: $(puesta)"
  # En Android espera a que lleves tres minutos sin usarla.
  for _ in $(seq 100); do
    [ "$(puesta || true)" = 9.9.9 ] && break
    sleep 5
  done
  sleep 10
  echo "Ahora: $(puesta)"
  if [ "$(puesta)" != 9.9.9 ] || ! abierta; then contar; echo "::error::No se ha actualizado sola, o no se ha vuelto a abrir."; exit 1; fi
  contar
  if [ "$RUNNER_OS" = macOS ]; then
    codesign --verify --deep --strict /Applications/NexoDrop.app
    codesign -d -r- /Applications/NexoDrop.app 2>&1 | grep designated | diff "$t/antes" - && echo "Para macOS sigue siendo la misma app"
  fi
}

"$1"
