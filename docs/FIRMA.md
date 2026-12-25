# La firma de la app de Android

Android solo deja actualizar una app con otra firmada con la misma clave. La de las versiones publicadas la tiene una sola persona y
no está en el repositorio. Quien compile por su cuenta usa `pruebas.keystore` y no necesita nada de esto.

> [!IMPORTANT]
> Quien tenga la clave puede hacer una app falsa que se instale encima de la buena. No la envíes a nadie ni la subas a ningún
> repositorio. Y si se pierde, nadie podrá actualizar: habrá que desinstalar la app y volver a emparejar.

## Crearla, una sola vez

En la Terminal del Mac o de Linux, o en Git Bash en Windows:

```bash
(cd ~ && test ! -e nexodrop-firma.pem && umask 077 && MSYS_NO_PATHCONV=1 openssl req -x509 -newkey rsa:4096 -sha256 -nodes -days 10950 -subj "/CN=NexoDrop" -keyout k.pem -out c.pem && cat k.pem c.pem > nexodrop-firma.pem && rm k.pem c.pem && echo "Lista: ~/nexodrop-firma.pem")
```

Guarda `nexodrop-firma.pem` en tu gestor de contraseñas. Si el archivo ya existe, la orden no hace nada, para no pisarlo.

## Dársela a GitHub

1. Copia el archivo entero: `pbcopy < ~/nexodrop-firma.pem` en Mac, `clip < ~/nexodrop-firma.pem` en Git Bash.
2. En el repositorio: Settings → Secrets and variables → Actions → New repository secret.
3. Nombre, `FIRMA_ANDROID`. En el valor, pega lo copiado.

GitHub la guarda cifrada y no vuelve a enseñarla. Solo la usa el trabajo `publicar` de Instaladores, en una máquina que no compila
nada. Sin ella no se publica ninguna versión.

## Comprobarla

La huella de la clave está en [`apps/android/firma.sha256`](../apps/android/firma.sha256), y no se publica nada firmado con otra. La
0.1.0 es la excepción: salió con la de pruebas. Cualquiera puede comparar la de un APK descargado:

```bash
apksigner verify --print-certs NexoDrop-Android.apk
```
