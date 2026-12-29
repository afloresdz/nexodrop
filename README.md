<p align="center">
  <a href="#qué-hace">
    <picture>
      <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/img/portada-oscuro-quieta.webp">
      <source media="(prefers-reduced-motion: reduce)" srcset="docs/img/portada-claro-quieta.webp">
      <source media="(prefers-color-scheme: dark)" srcset="docs/img/portada-oscuro.webp">
      <img src="docs/img/portada-claro.webp" alt="NexoDrop. Tus archivos, de un equipo a otro. Un vídeo sale de un portátil, llega a una torre y, después, una dirección copiada en la torre aparece en el móvil.">
    </picture>
  </a>
</p>

<p align="center">
  Fotos, archivos, enlaces y lo que acabas de copiar, entre tu Mac, tu PC y tu Android.<br>
  Directo por tu wifi. Sin cuentas ni nube.
</p>

<p align="center">
  <a href="#descargar"><b>Descargar</b></a>
  &nbsp;·&nbsp; <a href="#qué-hace">Qué hace</a>
  &nbsp;·&nbsp; <a href="#seguridad">Seguridad</a>
  &nbsp;·&nbsp; <a href="#compilar">Compilar</a>
  &nbsp;·&nbsp; <a href="LICENSE">Licencia MIT</a>
</p>

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/app-oscuro.webp">
  <img src="docs/img/app-claro.webp" alt="NexoDrop en un Mac, con los equipos en fila, un envío al 65 % y debajo lo último copiado y recibido. Delante, la app en un móvil Android.">
</picture>

## Qué hace

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/img/enviar-oscuro.webp">
        <img src="docs/img/enviar-claro.webp" alt="Tarjeta de un vídeo de 3,8 GB enviándose a una torre, al 65 %, con el gráfico de su velocidad">
      </picture>
      <h3>Envía lo que sea</h3>
      <p>Arrastra archivos o carpetas hasta un equipo, o elige NexoDrop en el menú Compartir de cualquier app, también en el ordenador. Ves a qué velocidad va en cada momento y, si se corta, al repetirlo sigue por donde iba.</p>
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/img/copiar-oscuro.webp">
        <img src="docs/img/copiar-claro.webp" alt="Un enlace, una imagen y una dirección, copiados en tres equipos distintos">
      </picture>
      <h3>Copia aquí, pega allí</h3>
      <p>Texto, enlaces e imágenes pasan solos de un equipo a otro. Desde Android es un toque en la notificación, para todos o para el que elijas: el sistema no deja que sea automático.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/img/cascos-oscuro.webp">
        <img src="docs/img/cascos-claro.webp" alt="Unos cascos y los tres equipos que pueden usarlos, con la torre elegida">
      </picture>
      <h3>Los cascos, donde los necesitas</h3>
      <p>Pásalos de un equipo a otro sin abrir los ajustes de Bluetooth. Nunca se mueven en mitad de una llamada, y los que no compartes ni se ven.</p>
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/img/emparejar-oscuro.webp">
        <img src="docs/img/emparejar-claro.webp" alt="Pregunta para emparejar: ¿muestra la tableta el mismo código de seis cifras? Debajo, «Es uno de mis equipos», que la empareja también con los demás">
      </picture>
      <h3>Seis cifras y listo</h3>
      <p>Compara el código en las dos pantallas una vez y el equipo nuevo queda emparejado con todos los tuyos, no solo con ese.</p>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/img/compartir-oscuro.webp">
        <img src="docs/img/compartir-claro.webp" width="640" alt="Ventana pequeña que sale al compartir doce archivos: debajo, una torre, un Pixel y un Galaxy entre los que elegir">
      </picture>
      <h3>Desde el menú Compartir de cualquier app</h3>
      <p>Elige NexoDrop en el Finder, el Explorador, el navegador o tu app de fotos, y pulsa a quién. Los enlaces se abren allí directamente.</p>
    </td>
  </tr>
</table>

| | Mac y Windows | Android |
|---|---|---|
| **Enviar** | Arrastrando hasta el equipo o desde Compartir | Desde Compartir o la app |
| **Recibir** | También con la ventana cerrada | También con la app cerrada |
| **Pegar lo copiado en otro equipo** | Automático | Automático |
| **Copiar para los demás** | Automático | Con un toque |
| **Abrir un enlace en otro equipo** | Sí | Sí |
| **Cascos Bluetooth** | Música y llamadas | Solo música |
| **Fuera de casa** | Con Tailscale u otra VPN | Con Tailscale u otra VPN |

En casa todo va por la red local, también entre routers distintos si se conocen entre ellos. Fuera, tus equipos se buscan solos por
el Tailscale o la VPN que ya tengas y, al volver, pasan otra vez a la red local. No hay que configurar nada.

El iPhone llegará más adelante. [Aquí está lo que permite cada sistema](docs/ANALISIS.md), con sus fuentes.

> [!NOTE]
> Es la versión 0.1 y acaba de salir. El cambio de cascos todavía no se ha probado con cascos reales, la app de Android solo se
> ha probado en un emulador, y el uso fuera de casa solo con redes simuladas. Las imágenes son de la app con datos de muestra.
> Si algo no te funciona, [cuéntalo aquí](https://github.com/afloresdz/nexodrop/issues).

## Seguridad

- **De equipo a equipo.** Los archivos no pasan por ningún servidor de NexoDrop: van por tu red local o, fuera de casa, por tu propia VPN.
- **Estar en la misma red no da acceso.** Ni en la misma VPN. Solo entran los equipos emparejados, y solo los tuyos saben en qué
  direcciones encontrarte.
- **Cifrado siempre.** TLS 1.3 en todo lo que viaja, y cada equipo comprueba la clave del otro en cada conexión.
- **Tú decides quién entra.** Un equipo sin emparejar no puede ver tu portapapeles, y sus archivos esperan a que los aceptes.
- **Si pierdes uno, fuera de todos.** Al quitar un equipo de los tuyos, los demás dejan de confiar en él. El que esté apagado se
  entera al volver.
- **Comprobado al llegar.** Cada archivo se verifica entero antes de aparecer en tu carpeta, y nunca sobrescribe otro.
- **Se actualiza sola, y solo con lo firmado.** Unas cuatro veces al día pregunta a GitHub si hay versión nueva, y la instala cuando
  no la estás usando. Se puede apagar en Ajustes.
- **Las contraseñas no salen.** Lo que tu gestor marca como secreto no se copia a los demás.

El protocolo, paso a paso, en [Arquitectura](docs/ARQUITECTURA.md#protocolo).

## Tus equipos, como son

NexoDrop reconoce el modelo de cada equipo y lo dibuja. Hay 83 modelos en 3D hechos para la app, y si no te convence el que sale
puedes elegir otro.

Los ves a lo grande o, si tienes muchos, en cuadrícula o en lista, igual en el ordenador que en el móvil. En el ordenador puedes
soltarles archivos y pasarles los cascos en las tres vistas; en el móvil, toca uno y elige qué mandarle.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/vistas-oscuro.webp">
  <img src="docs/img/vistas-claro.webp" alt="Los mismos equipos en un Mac y en dos móviles Android: en cuadrícula, cada uno en su ficha, y en lista, con un botón para enviarle archivos a cada uno">
</picture>

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/catalogo-oscuro.webp">
  <img src="docs/img/catalogo-claro.webp" alt="Los 83 modelos: portátiles, torres, sobremesas, consolas, móviles, tabletas, cascos y auriculares">
</picture>

## Descargar

La [última versión](https://github.com/afloresdz/nexodrop/releases/latest), para cada sistema:

| | | La primera vez |
|---|---|---|
| **Mac** | [NexoDrop-Mac.dmg](https://github.com/afloresdz/nexodrop/releases/latest/download/NexoDrop-Mac.dmg) | Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente |
| **Windows** | [NexoDrop-Windows.exe](https://github.com/afloresdz/nexodrop/releases/latest/download/NexoDrop-Windows.exe) | Más información → Ejecutar de todas formas |
| **Android 11 o posterior** | [NexoDrop-Android.apk](https://github.com/afloresdz/nexodrop/releases/latest/download/NexoDrop-Android.apk) | Permitir «Instalar apps desconocidas» |

En el Mac, NexoDrop aparece solo en el menú Compartir. En Windows se enciende en Ajustes y pide permiso de administrador una vez; sin
él, está en el clic derecho → «Enviar a».

El sistema avisa porque los instaladores aún no van firmados por un desarrollador registrado.

## Cómo está hecho

Un solo motor en Rust lleva la red, el cifrado, los archivos, el portapapeles y los cascos. Cada app es una interfaz encima.

```mermaid
flowchart LR
  E["Mac y Windows<br>Tauri y Svelte"] --> M
  A["Android<br>Kotlin y Compose"] --> M
  M(["nexo-core<br>motor en Rust"]) <-->|"QUIC y TCP con TLS 1.3<br>por tu red"| O(["El motor<br>del otro equipo"])
```

## Compilar

<details>
<summary><b>Mac y Windows</b></summary>
<br>

Hacen falta Rust 1.90+ y Node 22+. En Windows, además, las Build Tools de Visual Studio con el SDK de Windows y, para el instalador,
PowerShell 7; en macOS, las herramientas de Xcode.

```bash
cd apps/desktop
npm install
npm run tauri dev
```

Instalador para el sistema en el que estés:

```bash
npm run tauri build
```

Solo la interfaz, con equipos simulados: `npm run dev` y abre http://localhost:5199.

</details>

<details>
<summary><b>Android</b></summary>
<br>

Hacen falta JDK 21, el SDK 36, el NDK 30.0.16248370 y `rustup target add aarch64-linux-android`. Gradle compila también el motor:

```bash
cd apps/android
./gradlew :app:assembleRelease
```

El APK queda en `app/build/outputs/apk/release`. Para un emulador de PC, añade `-Pabis=x86_64`.

`pruebas.keystore` es una clave pública, solo para que cada versión se instale encima de la anterior. Como la tiene cualquiera,
no demuestra de quién viene un APK: para repartir la app hace falta [otra que no esté en el repositorio](docs/FIRMA.md#android).

</details>

<details>
<summary><b>Pruebas</b></summary>
<br>

```bash
cargo test -p nexo-core -p nexo-platform -p nexo-mobile
```

La interfaz de escritorio, usada con ratón y teclado en un navegador (`npm install --no-save playwright` si no lo tienes):

```bash
cd apps/desktop
npm run demo
node pruebas/interfaz.cjs chromium
```

Con el motor web del Mac, y la de Android en un móvil virtual, en GitHub: Actions → Interfaz → Run workflow.

Contra la app de Android en un emulador, `cargo run -p nexo-cli -- --puerto 47901` hace de ordenador. El emulador no ve los
anuncios de la red: en Añadir → escribir la dirección, `10.0.2.2:47901`.

Dos instancias en la misma máquina, con datos separados: arranca la app con `NEXO_DATOS=/ruta/a NEXO_NOMBRE=Ana`.

</details>

<details>
<summary><b>Todos los instaladores a la vez</b></summary>
<br>

En GitHub: Actions → Instaladores → Run workflow.

Para publicar una versión, escribe sus novedades en `docs/versiones/v0.2.0.md` y sube la etiqueta `v0.2.0`. Si todo sale bien, se
publica sola.

</details>

## Licencia y créditos

NexoDrop es software libre, de [afloresdz](https://github.com/afloresdz), con [licencia MIT](LICENSE): puedes usarla, cambiarla y
repartirla. Si la copias o haces un fork, conserva el aviso de copyright y la licencia. Se agradece también que digas a la vista
que tu versión parte de NexoDrop, con un enlace a https://github.com/afloresdz/nexodrop.

Los iconos de la interfaz son de [Phosphor](https://phosphoricons.com), con [su licencia MIT](docs/licencias/phosphor-icons.txt).
Los nombres de equipos y fabricantes son marcas de sus dueños; NexoDrop no tiene relación con ellos.
