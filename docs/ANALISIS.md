# Qué se puede hacer de verdad en cada sistema

Diciembre de 2026. Cada afirmación lleva su grado de certeza:

- **[V]** con fuente enlazada al final. La documentación de Android la leí directamente; las notas de prensa, los foros de
  Apple y los repositorios, a través de los extractos del buscador.
- **[C]** conocimiento técnico previo, sin contrastar en esta ronda. Hay que probarlo en un equipo real antes de prometerlo.

## Conclusión

Entre **Mac y Windows** se puede igualar la experiencia de Apple casi por completo, cascos incluidos.
En **Android** se llega cerca: casi todo es automático, salvo copiar *desde* el móvil, que exige un toque.
En **iPhone** el techo lo pone Apple: una app de terceros no puede leer el portapapeles en segundo plano ni mover
unos cascos Bluetooth. Ahí la meta realista es «un toque desde Compartir, el Centro de Control o el botón de Acción».

Por eso el producto no debe venderse como «Continuity en todas partes», sino como «todos tus equipos, juntos»,
y ser muy claro en cada equipo sobre lo que hace solo y lo que pide un toque.

## Función por función

| | macOS | Windows | Android | iPhone / iPad |
|---|---|---|---|---|
| Enviar archivos | Automático | Automático | Desde Compartir | Desde Compartir |
| Recibir archivos | En segundo plano | En segundo plano | Con servicio en primer plano y notificación fija | Solo con la app abierta |
| Portapapeles: recibir | Automático | Automático | Automático [C] | Al abrir la app |
| Portapapeles: enviar | Automático | Automático | Un toque [V] | Un toque |
| Traer los cascos | Sí, API pública | Sí, vía controlador de audio | Solo música, API no pública [V en código] | No |
| Soltar los cascos | Sí | Sí | Música sí; llamadas, con fecha de caducidad [V en código] | No |
| Abrir enlaces en otro equipo | Sí | Sí | Sí | Con notificación |

### Archivos (AirDrop)

- Desde noviembre de 2025 **Quick Share de Android habla con AirDrop** en los Pixel 10, y Google lo está extendiendo a
  otras marcas durante 2026 [V]. Exige que el iPhone esté en «Todos durante 10 minutos» [V]. No he encontrado nada
  equivalente para Windows [V, ausencia en la búsqueda]: **ese es el hueco más claro para NexoDrop**.
- Desde iOS 26 Apple ofrece el framework **Wi-Fi Aware**, que permite conexiones directas sin router a apps de la App
  Store, a partir del iPhone 12 [V]. Es la vía para no depender de la red. Aviso: en los foros de Apple hay
  desarrolladores que no consiguen que iPhone y Android se entiendan de forma fiable [V].
- Hablar el protocolo de Quick Share daría compatibilidad con Android **sin instalar nada en el móvil**. Existe una
  implementación en Rust, `rquickshare`, para Linux y macOS, publicada como GPL-3.0 [V]. Copiar su código obligaría a que
  NexoDrop fuera GPL: si se quiere otra licencia, hay que implementarlo aparte a partir del protocolo documentado.

### Portapapeles universal

- Android 10 y posteriores: *«Unless your app is the default input method editor (IME) or is the app that currently has
  focus, your app cannot access clipboard data»* [V]. Copiar en Android y pegar en el PC necesita un gesto: botón en la
  notificación, ajuste rápido o la acción del menú de texto.
- iOS muestra un aviso al leer el portapapeles y suspende las apps en segundo plano [C].
- **Atajo interesante si hay un Mac:** Apple ya sincroniza iPhone → Mac. NexoDrop ve esa copia en el Mac como cualquier otra
  y la reenvía a Windows y Android, así que el iPhone participaría sin app [C; primera prueba que haría].
- Los gestores de contraseñas marcan sus copias como secretas. NexoDrop respeta esas marcas en macOS y Windows.

### Cascos

- **macOS:** `IOBluetoothDevice` conecta y desconecta, es API pública.
- **Windows:** no hay API directa. Se envía `KSPROPERTY_ONESHOT_RECONNECT` al controlador a través de Core Audio, la misma
  técnica que usa el proyecto abierto ToothTray [V].
- **Android:** la música y las llamadas van por conexiones distintas, y el permiso no es el mismo.
  - *Música.* `BluetoothA2dp.connect` y `disconnect` están ocultas en el SDK, pero siguen abiertas a las apps
    (`@UnsupportedAppUsage`, sin versión límite) y solo piden `BLUETOOTH_CONNECT`, que concede la persona [V]. El
    servicio del sistema de Android 15 y 16, visto en LineageOS, tampoco exige más [V].
  - *Llamadas.* Conectar exige `MODIFY_PHONE_STATE`, reservado al sistema [V]. Desconectar aún se puede, pero la
    documentación avisa de que las apps que apunten a versiones posteriores a Android 17 necesitarán
    `BLUETOOTH_PRIVILEGED` [V].
  - En la práctica: un Android podría recibir los cascos para escuchar música, no garantizar el micrófono. Al no ser API
    pública, Google puede cerrarla y Google Play puede poner pegas [C]. Falta probarlo en un móvil.
- **iPhone:** `AudioAccessoryKit` (iOS 26.4, solo UE) permite el cambio automático, pero lo integra **el fabricante de los
  cascos**, no una app como NexoDrop [V].
- Límite físico: si el iPhone tiene cogidos unos cascos sin multipunto, nadie puede quitárselos. Con multipunto suele
  bastar con conectar desde el otro lado [C].

### Continuar una tarea (Handoff)

Android 17 estrena una API de Handoff: cada actividad llama a `setHandoffEnabled()` y puede tener alternativa web [V].
Es entre dispositivos Android. Entre sistemas distintos lo que funciona es **mandar el enlace**, y eso ya está hecho.

### Red local

Las apps que apuntan a Android 17 (SDK 37) necesitan pedir `ACCESS_LOCAL_NETWORK` para cualquier conexión local [V].
macOS e iOS tienen un permiso similar [C]. Hay que explicarlo en el primer arranque: si se rechaza, no funciona nada.

## Decisiones

| Decisión | Por qué | Qué cuesta |
|---|---|---|
| Un motor en Rust para todo: red, cifrado, archivos, portapapeles y cascos | Una sola implementación del protocolo y de la seguridad | Las APIs de cada sistema se escriben una a una |
| Escritorio con Tauri 2: motor en Rust, interfaz web en la vista del sistema | Una interfaz idéntica en Mac y Windows; al cerrar la ventana se libera y queda solo el motor | La interfaz no es SwiftUI ni WinUI |
| Móvil con interfaz nativa (SwiftUI y Compose) sobre el mismo motor | En el móvil la app *es* Compartir, widgets, ajustes rápidos y notificaciones: Swift y Kotlin hacen falta igualmente | Dos interfaces más |
| Sin cuentas ni servidores | Privacidad, coste cero y cero dependencia | Fuera de casa hace falta Tailscale u otra VPN. Un relé cifrado puede venir después |

## Plan

1. **Escritorio (en marcha).** Probar en un Mac y un PC reales: cascos, portapapeles, cortafuegos de Windows, permisos de
   macOS. Terminado cuando se use a diario sin tocar nada.
2. **Android (hecha, falta probarla en móviles reales).** Servicio en primer plano, Compartir, ajuste rápido para copiar,
   cascos para música. Probada en un emulador de Android 14 contra el motor de escritorio. Sin probar: los cascos, el gasto
   de batería y las capas de cada fabricante, que a veces cierran las apps en segundo plano.
3. **iPhone.** Extensión de Compartir, control del Centro de Control, atajos, Wi-Fi Aware.
4. **Quick Share en el escritorio.** Recibir desde cualquier Android sin instalar nada.
5. **Más allá de la red local.** Con Tailscale u otra VPN ya funciona. Falta un relé cifrado para quien no tenga, y las notificaciones del móvil en el ordenador.

Para distribuir hará falta una cuenta de Apple Developer (firma y notarización) y un certificado de firma en Windows; sin
ellos ambos sistemas mostrarán avisos de seguridad [C].

En Android, instalar el APK directamente funciona sin registro salvo en Brasil, Indonesia, Singapur y Tailandia, donde desde
el 30 de septiembre de 2026 Google exige que el desarrollador esté verificado; la ampliación al resto del mundo está
anunciada para 2027. Sin verificar quedan el «flujo avanzado», con reinicio y un día de espera, y la instalación por cable
[V].

## Lo que no he podido comprobar

La web de la Comisión Europea sobre la DMA y el blog de Google no son accesibles desde el entorno en el que se hizo esto.
Queda pendiente la lista completa de móviles con Quick Share ↔ AirDrop.

Lo de los cascos en Android sale de leer código, no de probarlo: el del SDK de Android 17 es de Google; el del servicio,
de la copia de LineageOS para Android 15 y 16. El servicio de Android 17 no lo he visto, y cada fabricante puede cambiarlo.

## Fuentes

- [Permiso de red local, Android Developers](https://developer.android.com/privacy-and-security/local-network-permission)
- [Cambios de privacidad en Android 10](https://developer.android.com/about/versions/10/privacy/changes)
- [Verificación de desarrolladores de Android](https://developer.android.com/developer-verification) y
  [su calendario](https://android-developers.googleblog.com/2026/06/android-developer-verification.html)
- [Novedades de Android 17: Handoff](https://developer.android.com/about/versions/17/features)
- [MacRumors: Quick Share y AirDrop llegan a más móviles (junio de 2026)](https://macrumors.com/2026/06/02/google-airdrop-support-more-android-phones)
- [MacRumors: ampliación anunciada en febrero de 2026](https://www.macrumors.com/2026/02/11/airdrop-quick-share-interoperability-more-phones/)
- [MacRumors: Wi-Fi Aware en iOS 26](https://www.macrumors.com/2025/06/21/ios-26-adding-two-new-wi-fi-features/)
- [Foro de Apple: Wi-Fi Aware entre iOS 26 y Android](https://developer.apple.com/forums/thread/790195)
- [MacObserver: AudioAccessoryKit](https://www.macobserver.com/news/apple-introduces-audioaccessorykit-for-third-party-headphones-on-iphone/)
- [Apple: solicitudes de interoperabilidad en la UE](https://developer.apple.com/support/ios-interoperability)
- [rquickshare](https://github.com/Martichou/rquickshare) y [NearDrop](https://github.com/grishka/NearDrop)
- [ToothTray](https://github.com/m2jean/ToothTray)
- Código de Android: paquete `sources;android-37.2` del SDK (`BluetoothA2dp.java`, `BluetoothHeadset.java`) y el
  [servicio Bluetooth en LineageOS](https://github.com/LineageOS/android_packages_modules_Bluetooth/tree/lineage-23.2/android/app/src/com/android/bluetooth)
- [DEV: audio Bluetooth en Android por reflexión](https://dev.to/olise/connecting-to-bluetooth-audio-devices-in-android-1fm7)
