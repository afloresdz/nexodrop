# Arquitectura

```
apps/desktop/src          Interfaz (Svelte). Dibuja un Snapshot y manda órdenes.
apps/desktop/src-tauri    Ventana, bandeja, notificaciones, puente.
crates/nexo-core          El motor. No conoce ningún sistema operativo.
crates/nexo-platform      Portapapeles, cascos y batería de macOS, Windows y Linux.
crates/nexo-cli           Consola para probar entre equipos.
art/                      Modelos 3D de los equipos, los fondos y el icono.
```

El motor recibe un `Host` (portapapeles, cascos, batería) y ofrece dos cosas: `snapshot()`, el estado entero, y métodos
para actuar. Un cliente de Android o iPhone implementa ese `Host` en Kotlin o Swift y reutiliza todo lo demás.

## Protocolo

1. **Identidad.** Cada equipo crea un par de claves Ed25519. Su identificador es el BLAKE3 de la clave pública.
2. **Descubrimiento.** mDNS, `_nexo._udp.local`. El nombre solo se anuncia en modo «Todos»; en «Mis equipos» viaja solo
   el identificador. Si la red bloquea mDNS, se usa la última dirección conocida o una escrita a mano.
3. **Conexión.** QUIC con TLS 1.3 y certificados en los dos sentidos. El identificador se comprueba contra la clave usada
   en el handshake, así que no se puede suplantar.
4. **Emparejado.** Seis cifras derivadas de ambas claves y dos números aleatorios. Quien inicia se compromete con el suyo
   antes de ver el otro: un intermediario solo tiene un intento, con una probabilidad entre un millón. Deben aceptar las
   dos personas.
5. **Mensajes.** MessagePack con nombres de campo, un stream por petición. Se pueden añadir campos sin romper versiones.
   El estado de cada equipo (nombre, batería, cascos) va numerado: como los streams pueden adelantarse, se descarta el
   que llegue tarde.
6. **Archivos.** Oferta → aceptación con los bytes que ya se tienen → hasta cuatro archivos en paralelo → BLAKE3 de cada
   uno. Se escriben en `.nexo-partial` y solo aparecen con su nombre cuando están completos y verificados.
7. **Portapapeles.** Reloj de Lamport para copias simultáneas. Tras escribir se relee lo escrito para no reenviarlo.
8. **Cascos.** Pedir a quien los tiene que los suelte → conectar con reintentos → si falla, devolverlos. Nunca durante una
   llamada; el cambio automático tampoco si allí suena algo.

## Qué puede hacer cada cual

| | Emparejado | Desconocido, en modo «Todos» | Desconocido, en otro modo |
|---|---|---|---|
| Conectar | Sí | Sí | Se corta tras el handshake |
| Ver batería y cascos | Sí | No, solo nombre y tipo | No |
| Enviar archivos | Según el ajuste | Siempre pregunta | No |
| Portapapeles, enlaces, cascos | Según el ajuste (los enlaces, siempre) | No | No |

Los nombres de archivo recibidos se limpian (rutas, nombres reservados de Windows, caracteres que ocultan la extensión) y
nunca se sobrescribe nada. Los enlaces solo pueden ser `http` o `https`.

## Imágenes de la interfaz

Los equipos son renders de Blender con un hueco en la pantalla: la app dibuja detrás el fondo, el progreso y los avisos.
`art.json` guarda dónde cae ese hueco. Para rehacerlos hacen falta Python 3.13, `bpy==5.3.0`, `numpy` y `pillow`:

```bash
mkdir -p renders && python art/devices.py renders 128 | tee renders/log.txt
```

```bash
python art/wallpapers.py renders 40
```

```bash
python art/export.py renders renders/log.txt apps/desktop/src/art
```

El icono: `python art/icon.py icono.png 96` y, en `apps/desktop`, `npx tauri icon icono.png`.

## Deuda conocida

- La clave privada está en un archivo que solo puede leer el usuario; debería ir al llavero de cada sistema.
- El identificador es fijo en mDNS: alguien en la misma red puede reconocer un equipo entre visitas.
- El cifrado usa `ring`, sin intercambio de claves poscuántico. Se cambia por `aws-lc-rs` en `transport.rs`.
- En Linux no se detectan las copias marcadas como secretas, y no hay control de cascos.
- LE Audio en Windows sin probar: la dirección se extrae del identificador A2DP clásico.
- Nadie externo ha auditado la seguridad.
