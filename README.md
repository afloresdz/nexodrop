# Nexo (nombre provisional)

Archivos, portapapeles y cascos compartidos entre Mac, Windows y, más adelante, Android e iPhone. Sin cuentas ni nube.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/oscuro.webp">
  <img src="docs/img/claro.webp" alt="Ventana de Nexo: portátil, torre con monitor, cascos y dos móviles en fila, con un envío en marcha en la pantalla de la torre y, debajo, tarjetas con lo copiado y lo recibido">
</picture>

Cada aparato se dibuja según su modelo. En su panel, «Cambiar aspecto» deja elegir entre 83 dibujos propios, inspirados en
los equipos más conocidos.

- [Qué se puede hacer en cada sistema](docs/ANALISIS.md)
- [Arquitectura y seguridad](docs/ARQUITECTURA.md)

## Ejecutar

Hacen falta Rust 1.90+ y Node 22+. En Windows, además, las Build Tools de Visual Studio; en macOS, las herramientas de Xcode.

```bash
cd apps/desktop
npm install
npm run tauri dev
```

Instalador para el sistema en el que estés:

```bash
cd apps/desktop
npm run tauri build
```

Para Mac y Windows a la vez: en GitHub, Actions → Instaladores → Run workflow. No van firmados por un desarrollador
registrado, así que la primera vez hay que autorizarlos: en el Mac, en Ajustes del Sistema → Privacidad y seguridad; en
Windows, «Más información» → «Ejecutar de todas formas».

Solo la interfaz, con equipos simulados: `npm run dev` y abre http://localhost:5199.

## Probar

```bash
cargo test -p nexo-core -p nexo-platform
```

Para Android, con el NDK instalado (`$NDK/toolchains/llvm/prebuilt/<sistema>/bin` en el `PATH`):

```bash
CC_aarch64_linux_android=aarch64-linux-android28-clang AR_aarch64_linux_android=llvm-ar CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=aarch64-linux-android28-clang cargo build -p nexo-core --target aarch64-linux-android
```

Dos instancias en la misma máquina, con datos separados: arranca la app con `NEXO_DATOS=/ruta/a NEXO_NOMBRE=Ana`.
