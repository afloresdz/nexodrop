# Arquitectura

```
apps/desktop/src          Interfaz (Svelte). Dibuja un Snapshot y manda órdenes.
apps/desktop/src-tauri    Ventana, bandeja, notificaciones, puente.
apps/android              App de Android (Kotlin y Compose): interfaz, servicio, Compartir y ajuste rápido.
crates/nexo-core          El motor. No conoce ningún sistema operativo.
crates/nexo-platform      Portapapeles, cascos y batería de macOS, Windows y Linux.
crates/nexo-mobile        El motor visto desde el móvil: funciones JNI que hablan en JSON.
crates/nexo-cli           Consola para probar entre equipos.
art/                      Modelos 3D de los equipos y los fondos.
art/marca/                Logo, símbolo y colores de NexoDrop.
```

El motor recibe un `Host` (portapapeles, cascos, batería) y ofrece dos cosas: `snapshot()`, el estado entero, y métodos
para actuar. La app de Android implementa ese `Host` en Kotlin y reutiliza todo lo demás; la de iPhone hará lo mismo en Swift.

## Protocolo

1. **Identidad.** Cada equipo crea un par de claves Ed25519. Su identificador es el BLAKE3 de la clave pública.
2. **Descubrimiento.** mDNS, `_nexo._udp.local`. El nombre solo se anuncia en modo «Todos»; en «Mis equipos» viaja solo
   el identificador. Si la red bloquea mDNS, se usa la última dirección conocida o una escrita a mano.
3. **Conexión.** QUIC con TLS 1.3 y certificados en los dos sentidos. El identificador se comprueba contra la clave usada
   en el handshake, así que no se puede suplantar.
4. **Emparejado.** Seis cifras derivadas de ambas claves y dos números aleatorios. Quien inicia se compromete con el suyo
   antes de ver el otro: un intermediario solo tiene un intento, con una probabilidad entre un millón. Deben aceptar las
   dos personas. Al aceptar, cada una dice si el otro equipo es suyo; si lo dicen las dos, pasa a ser de la familia.
5. **Mensajes.** MessagePack con nombres de campo, un stream por petición. Se pueden añadir campos sin romper versiones.
   El estado de cada equipo (nombre, batería, cascos) va numerado: como los streams pueden adelantarse, se descarta el
   que llegue tarde.
6. **Archivos.** Oferta → aceptación con los bytes que ya se tienen → hasta cuatro archivos en paralelo → BLAKE3 de cada
   uno. Se escriben en `.nexo-partial` y solo aparecen con su nombre cuando están completos y verificados. El motor parte cada
   envío en sesenta tramos y guarda a qué velocidad fue cada uno: es lo que dibuja el gráfico. Lo que ya estaba de un intento
   anterior no cuenta como velocidad. El disco va en su propio hilo, al leer y al escribir, para que la red no lo espere.
   En la red local van por TCP (más abajo).
7. **Portapapeles.** Reloj de Lamport que arranca en la hora del equipo. Solo desempata copias hechas con menos de cinco
   segundos de diferencia: fuera de eso vale la última en llegar, aunque un equipo tenga mal la hora. Tras escribir se relee
   lo escrito para no reenviarlo.
8. **Cascos.** Pedir a quien los tiene que los suelte → conectar con reintentos → si falla, devolverlos. Nunca durante una
   llamada; el cambio automático tampoco si allí suena algo. Solo se ven los que tienen al menos dos equipos de los que comparten
   cascos entre sí. Los que la persona no comparte no se ven ni se mueven en ninguno de los suyos: la decisión viaja con la familia y
   vale la última. Cada equipo cuenta cuáles tiene solo a aquellos con los que los comparte, y los que el sistema da dos veces (por
   Bluetooth clásico y de bajo consumo) se juntan en uno (`audio::unify`).

## Familia

Los equipos de una misma persona. Uno nuevo se empareja con cualquiera de ellos y queda emparejado con todos; al quitarlo en uno,
deja de tener acceso en todos. En la app se llama «mis equipos». Está en `crates/nexo-core/src/family.rs`.

- **No hay un equipo principal.** Cada uno guarda la lista entera y la cuenta a los demás al conectarse y cuando cambia. Con la
  lista va la última dirección de cada uno, así que se encuentran aunque la red bloquee mDNS.
- **Las altas y las bajas llevan una marca** mayor que todas las que conoce quien la pone. Gana la más alta y, a igualdad, la
  baja: todas las listas acaban iguales, lleguen en el orden que lleguen y aunque los relojes no coincidan.
- **Un equipo quitado se recuerda.** No puede volver por medio de otro que aún no se ha enterado, ni traer a nadie nuevo. Solo
  vuelve si alguien lo empareja otra vez.
- **El que estaba apagado se entera al volver**, con el primero de la familia que encuentre.
- **El equipo de otra persona** se empareja solo con el que tiene delante. Puede enviarle archivos, preguntando; lo demás empieza
  apagado.
- Una app anterior a esto empareja de dos en dos, como antes.

## Redes

Tres casos: la red local, un túnel (Tailscale u otra VPN) y nada. Qué es cada cosa se decide en `network.rs`; a quién llamar y con
qué conexión quedarse, en `links.rs`.

- **La red local va primero.** Se llama a la vez por todos los caminos, pero a la local se le dan 400 ms de ventaja. Si se va por un
  túnel se sigue buscando la local, y al encontrarla se pasa a ella sin cortar lo que esté en marcha.
- **Cada equipo cuenta a su familia en qué direcciones está**, las de la red local y las del túnel, y las vuelve a contar cuando
  cambian. Por eso se encuentran fuera de casa sin escribir nada. A los equipos de otra persona no se les cuentan.
- **Solo direcciones privadas**, al contarlas y otra vez al recibirlas, y ocho como mucho: nadie puede hacer que tus equipos llamen a
  un servidor de fuera. Una dirección recibida solo sirve para intentar la conexión; el otro tiene que demostrar con su clave quién
  es, como siempre. Compartir Tailscale o VPN no da ningún permiso.
- **No se llama por la red equivocada.** La dirección de un túnel solo se prueba si el túnel está abierto, y las de casa no se
  prueban con los datos del móvil.
- **Fuera de la red local** no se turnan los cascos, y las imágenes copiadas de más de 1 MB no salen solas. Lo que la persona envía a
  propósito va siempre.
- **En la red local, los archivos van por TCP**, con el mismo TLS y las mismas claves; todo lo demás sigue por QUIC. QUIC va sobre UDP,
  y macOS lo atiende paquete a paquete, pasando cada uno por el cortafuegos y los filtros de red: en un M4 Pro eso llena un núcleo
  a unos 35 MB/s. Al aceptar un envío de 2 MB o más, quien recibe abre un puerto para ese envío, solo en la dirección por la que ya
  se hablan, y lo dice en la respuesta. Solo entra la clave de quien lo ofreció, y se cierra al acabar. Si quien envía no consigue
  entrar en 1,5 s, los archivos van por QUIC y durante dos minutos no lo vuelve a intentar. Con una versión anterior, igual. Está en
  `fast.rs`.
- **Un paquete perdido no siempre es una red llena.** El control de congestión habitual (Cubic) frena un 30 % con cada pérdida, y por
  wifi se pierden paquetes sueltos con la red libre. El de `congestion.rs` es Cubic, pero solo frena si además los paquetes esperan en
  cola, si se pierde más del 2 % o si la red avisa. BBR también llenaba el enlace en las pruebas, pero tirando uno de cada cuatro
  paquetes.
- **Varias subredes en casa** (192.168.4.x, 192.168.45.x…): si los routers se conocen, funciona igual que en una. mDNS no pasa de un
  router a otro, así que el primer emparejado se hace por dirección; los demás equipos se enteran por la familia. Con routers en
  cascada solo se puede llamar hacia arriba, y dos equipos que cuelgan de routers distintos no se alcanzan sin un túnel.
- **Una VPN que tapa la red local** se detecta mirando por dónde saldría el tráfico, y la app lo avisa.

En Android, el servicio avisa al motor cuando cambia la red o se enciende la pantalla. Los demás sistemas miran las interfaces cada
pocos segundos.

## Qué puede hacer cada cual

| | Emparejado | Desconocido, en modo «Todos» | Desconocido, en otro modo |
|---|---|---|---|
| Conectar | Sí | Sí | Se corta tras el handshake |
| Ver batería y cascos | Sí | No, solo nombre y tipo | No |
| Enviar archivos | Según el ajuste | Siempre pregunta | No |
| Portapapeles, enlaces, cascos | Según el ajuste (los enlaces, siempre) | No | No |

Los nombres de archivo recibidos se limpian (rutas, nombres reservados de Windows, caracteres que ocultan la extensión) y
nunca se sobrescribe nada. Los enlaces solo pueden ser `http` o `https`.

## Android

- `NexoService` es un servicio en primer plano de tipo `connectedDevice`. Mantiene el motor con la app cerrada, vuelve solo si
  Android cierra el proceso y arranca al encender el móvil. La notificación fija es obligatoria; va en silencio y
  lleva a la vista los botones para copiar en los demás.
- Con «Disponible con la app cerrada» apagado, el motor se para tres minutos después de salir de la app, cuando no quede ningún
  envío en marcha.
- Escuchar los anuncios de la red gasta batería, así que solo se hace con la pantalla encendida. Los equipos conocidos se
  reencuentran por su última dirección.
- Android solo deja leer el portapapeles a la app que tiene el foco. El ajuste rápido y la notificación abren `ClipActivity`,
  una ventana invisible que lo toma, manda lo copiado y se cierra. «Copiar para uno» abre `PickActivity`, que enseña lo copiado y
  pregunta a quién. En el menú del texto seleccionado no hace falta ni copiar.
- Lo que se comparte desde otra app llega como contenido prestado, sin ruta: el motor lo lee del descriptor abierto
  (`send_shared`), sin copiarlo antes.
- Lo recibido va a `Download/NexoDrop`, sin pedir permiso de almacenamiento.
- Los cascos usan por reflexión métodos que no son API pública. Si el fabricante los quita, la app lo dice y sigue sin ellos.

## Compartir desde el escritorio

`share.rs` recibe lo que llega del sistema y abre una ventana pequeña que pregunta a quién. Si la app estaba cerrada, sale solo esa
ventana. La interfaz ve el nombre y el tamaño de lo compartido, nunca las rutas.

- **Mac.** El menú solo admite una extensión dentro de la app: `compartir/mac`, en Objective-C, que corre aparte y encerrada. Los
  archivos los entrega con `openURLs`: así macOS sabe que los da la persona y no pregunta por la carpeta. Para eso, `Info.plist` declara
  que la app abre cualquier archivo, sin ofrecerse para ninguno. Los textos y enlaces van por un portapapeles propio.
  macOS trae las extensiones apagadas; NexoDrop enciende la suya una vez con `pluginkit` y, si la persona la quita, no insiste.
  `firmar-mac.sh` la firma antes que la app, con su encierro: sin él, macOS no la carga.
- **Windows.** Solo admite a quien tiene un paquete firmado por alguien en quien confía el equipo. El nuestro, `compartir/windows`, no
  lleva programa dentro: dice dónde está el instalado. La clave que lo firma nace al compilar, firma ese paquete y se destruye. Al
  encenderlo en Ajustes, un ayudante con permiso de administrador confía en su certificado, espera a que el paquete quede instalado y
  deja de confiar (`share_windows.rs`). Las actualizaciones no lo tocan. Si algún día cambia `AppxManifest.xml`, habrá que instalarlo otra
  vez, con el permiso.
- Al compartir, Windows arranca otro proceso con la identidad del paquete. Recoge lo compartido, lo deja en la caché de la app y arranca
  la de siempre, que avisa a la que esté abierta.
- **«Enviar a»**, en el Explorador, es un acceso directo que pone el instalador. Pasa las rutas en la orden, igual que soltar archivos
  sobre el icono.

`Compartir`, en Actions, lo prueba con los instaladores que haya hecho `Instaladores`: los instala, comparte desde otra app pulsando en
el menú del sistema y mira qué ventana sale.

## Actualizaciones

Junto a los instaladores se publica `NexoDrop-version.txt`: la versión y la huella SHA-256 de cada archivo, firmadas con la clave de
[FIRMA.md](FIRMA.md). Las apps llevan dentro la huella de esa clave. Piden la lista veinte segundos después de arrancar y cada seis
horas; si no pueden, lo repiten a los diez minutos. `update.rs`, en `nexo-core`, decide si es auténtica y más nueva; bajarla e instalarla es cosa de cada sistema.

- **Quien solo controle la descarga no puede colar nada**: sin la clave no hay lista válida, y lo que no coincida con la huella se
  tira. Tampoco vale volver a una versión anterior.
- **Se instala cuando no se usa**: sin ventana abierta, ni envíos, ni preguntas pendientes. En Ajustes hay un botón para no esperar, y
  un interruptor para que no lo haga sola.
- **Mac.** Saca la app del `.dmg`, la deja al lado y las intercambia de golpe, así que nunca falta ninguna. Si macOS no lo permite, o
  se abrió desde el propio `.dmg`, Ajustes lleva a la descarga.
- **Windows.** Lanza el instalador en silencio, que cierra la app, la cambia y la vuelve a abrir.
- **Android.** Se la da al sistema, que además exige que lleve la misma firma que la instalada. Desde Android 12 no pregunta si la
  persona ha permitido a NexoDrop instalar apps; si no, avisa y se confirma con un toque. Espera a que lleve tres minutos sin usarse, y
  con datos móviles no baja nada sola.

`Actualización`, en Actions, lo comprueba de verdad en los tres: instala una versión, publica otra en la propia máquina y espera a que
se cambie.

## Imágenes de la interfaz

Cada aparato se dibuja como es: 83 modelos propios de portátiles, torres, consolas, móviles, tabletas y cascos, inspirados
en las familias más conocidas y sin logotipos. Son renders de Blender con un hueco en la pantalla; la app dibuja detrás
el fondo, el progreso y los avisos.

Qué dibujo toca lo decide `crates/nexo-core/src/catalog.rs` con lo que dice el sistema:

| | De dónde sale |
|---|---|
| macOS | `product-name` del árbol de dispositivos o, en los Intel, `hw.model` |
| Windows | Fabricante, familia, producto y tipo de caja de la BIOS, en el registro |
| Linux | Los mismos datos, en `/sys/class/dmi/id` |
| Cascos | Su nombre Bluetooth |

- A los demás equipos solo les llega la familia («thinkpad»), nunca el modelo exacto, y solo si están emparejados.
- Una torre montada por piezas no dice qué caja lleva: se propone una.
- La persona puede elegir otro aspecto. El de su equipo lo ven los demás; el que elige para otro equipo o para unos
  cascos se queda en el suyo.

Para añadir un modelo: su descripción en `art/laptops.py`, `desktops.py`, `towers.py`, `phones.py`, `headphones.py` o `buds.py`, una regla en
`catalog.rs` y su nombre en `apps/desktop/src/lib/art.ts`. Hacen falta Python 3.13, `bpy==5.3.0`, `numpy` y `pillow`.
Sin nombres detrás, `render.py` los hace todos y tarda; `RES=.5` y 12 muestras bastan para un borrador.

```bash
mkdir -p renders && RES=.75 python art/render.py renders 48 thinkpad pixel | tee renders/modelos.log
```

```bash
python art/wallpapers.py renders 40
```

`export.py` rehace `art.json` con lo que encuentre en la carpeta, así que ahí tienen que estar todos los renders y sus registros.

```bash
python art/export.py renders apps/desktop/src/art
```

### Las del README

Salen de la propia app con equipos simulados, en claro y en oscuro, así que al cambiar la interfaz basta con volver a hacerlas.
Hacen falta Playwright y Pillow. En `apps/desktop`:

```bash
npm run demo
```

Y desde la raíz; `portada`, `app` o cualquier otra escena detrás de la carpeta rehace solo esa:

```bash
node art/readme/generar.cjs /tmp/readme
```

```bash
python art/readme/empaquetar.py /tmp/readme docs/img
```

La portada son 240 fotogramas en cada tema y tarda un par de minutos. El móvil que sale delante de la ventana es una captura del emulador:
`art/readme/android-claro.webp` y `android-oscuro.webp`, de 720 × 1600.

## Marca

El código, los paquetes y el servicio de red conservan el nombre corto, `nexo`: cambiarlo separaría los equipos ya emparejados.

Los colores están en `art/marca/colores.json` y se repiten en `app.css` y `Theme.kt`. El azul dice dónde pulsar; el naranja es
solo para lo que está en camino, siempre con su cifra; la menta y el violeta, solo para la N. El logo sale en la bienvenida y en
los ajustes del propio equipo; el resto de la app es de los equipos.

`python art/marca/generar.py` saca de los SVG el logo de cada app, los iconos de Android y los de partida para el escritorio. Con
esos, en `apps/desktop`:

```bash
npx tauri icon ../../art/marca/icono-windows.svg -o /tmp/iconos
```

```bash
npx tauri icon ../../art/marca/icono-mac.svg -o /tmp/iconos-mac
```

De la segunda salida solo se usa `icon.icns`: el Mac espera margen alrededor de la placa. La bandeja sale de `tray.svg` a 44
píxeles y de `tray-windows.svg` a 32, con `-p`.

## Deuda conocida

- La clave privada está en un archivo que solo puede leer el usuario; debería ir al llavero de cada sistema.
- El identificador es fijo en mDNS: alguien en la misma red puede reconocer un equipo entre visitas.
- El cifrado usa `ring`, sin intercambio de claves poscuántico. Se cambia por `aws-lc-rs` en `transport.rs`.
- En Linux no se detectan las copias marcadas como secretas, y no hay control de cascos.
- LE Audio en Windows sin probar: la dirección se extrae del identificador A2DP clásico.
- Las altas de la familia no van firmadas por quien las hace. Un equipo robado con la app modificada podría colar a otro mientras
  alguno de los tuyos siga sin saber que lo has quitado. Se vería en la lista, con un aviso.
- Si un equipo se desvincula sin nadie más conectado, los demás lo ven como desconectado hasta que se quite también allí.
- Tailscale se ha probado con un túnel simulado que usa sus direcciones, no con su app.
- Fuera de casa sin túnel no hay conexión: haría falta un relé.
- Nadie externo ha auditado la seguridad.
