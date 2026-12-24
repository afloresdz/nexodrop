<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="art/marca/logo-oscuro.svg">
    <img src="art/marca/logo-claro.svg" alt="NexoDrop" height="56">
  </picture>
</h1>

**Tus archivos, de un equipo a otro.** También lo que acabas de copiar, tus enlaces y tus cascos. Para Mac, Windows, Android y,
más adelante, iPhone. Sin cuentas ni nube.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/oscuro.webp">
  <img src="docs/img/claro.webp" alt="Ventana de NexoDrop: portátil, torre con monitor, cascos y dos móviles en fila, con un envío en marcha en la pantalla de la torre y, debajo, tarjetas con lo copiado y lo recibido">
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

Para Mac, Windows y Android a la vez: en GitHub, Actions → Instaladores → Run workflow. No van firmados por un desarrollador
registrado, así que la primera vez hay que autorizarlos: en el Mac, en Ajustes del Sistema → Privacidad y seguridad; en
Windows, «Más información» → «Ejecutar de todas formas»; en Android, permitir «Instalar apps desconocidas» a la app con la
que abras el APK.

Solo la interfaz, con equipos simulados: `npm run dev` y abre http://localhost:5199.

### Android

Android 11 o posterior. Para compilarla hacen falta JDK 21, el SDK 36, el NDK 30.0.16248370 y
`rustup target add aarch64-linux-android`. Gradle compila también el motor:

```bash
cd apps/android
./gradlew :app:assembleRelease
```

El APK queda en `app/build/outputs/apk/release`. Para un emulador de PC, añade `-Pabis=x86_64`.

`pruebas.keystore` es una clave pública, solo para que cada versión se instale encima de la anterior. Para Google Play hará
falta otra que no esté en el repositorio.

## Probar

```bash
cargo test -p nexo-core -p nexo-platform -p nexo-mobile
```

Contra la app de Android en un emulador, `cargo run -p nexo-cli -- --puerto 47901` hace de ordenador. El emulador no ve los
anuncios de la red: en Añadir → escribir la dirección, `10.0.2.2:47901`.

Dos instancias en la misma máquina, con datos separados: arranca la app con `NEXO_DATOS=/ruta/a NEXO_NOMBRE=Ana`.
