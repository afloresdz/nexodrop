# Las firmas de las apps

Hay dos, una para Android y otra para Mac, cada una con su clave. Las tiene una sola persona y no están en el repositorio. Quien
compile por su cuenta no necesita nada de esto.

> [!IMPORTANT]
> Quien tenga una de estas claves puede hacer una app falsa que pase por la buena. No las envíes a nadie ni las subas a ningún
> repositorio.

## Android

Android solo deja actualizar una app con otra firmada con la misma clave. Si se pierde, nadie podrá actualizar: habrá que desinstalar
la app y volver a emparejar. Quien compile por su cuenta usa `pruebas.keystore`.

### Crearla, una sola vez

En la Terminal del Mac o de Linux, o en Git Bash en Windows:

```bash
(cd ~ && test ! -e nexodrop-firma.pem && umask 077 && MSYS_NO_PATHCONV=1 openssl req -x509 -newkey rsa:4096 -sha256 -nodes -days 10950 -subj "/CN=NexoDrop" -keyout k.pem -out c.pem && cat k.pem c.pem > nexodrop-firma.pem && rm k.pem c.pem && echo "Lista: ~/nexodrop-firma.pem")
```

Guarda `nexodrop-firma.pem` en tu gestor de contraseñas. Si el archivo ya existe, la orden no hace nada, para no pisarlo.

### Dársela a GitHub

1. Copia el archivo entero: `pbcopy < ~/nexodrop-firma.pem` en Mac, `clip < ~/nexodrop-firma.pem` en Git Bash.
2. En el repositorio: Settings → Secrets and variables → Actions → New repository secret.
3. Nombre, `FIRMA_ANDROID`. En el valor, pega lo copiado.

GitHub la guarda cifrada y no vuelve a enseñarla. Solo la usa el trabajo `publicar` de Instaladores, en una máquina que no compila
nada. Sin ella no se publica ninguna versión.

### Comprobarla

La huella de la clave está en [`apps/android/firma.sha256`](../apps/android/firma.sha256), y no se publica nada firmado con otra. La
0.1.0 es la excepción: salió con la de pruebas. Cualquiera puede comparar la de un APK descargado:

```bash
apksigner verify --print-certs NexoDrop-Android.apk
```

## Mac y actualizaciones

macOS recuerda a qué app has dado cada permiso por su firma. Sin una fija, cada versión es para él otra app, y al actualizar deja de
aplicarle «Red local» y el cortafuegos. Esta clave la hace uno mismo: no es de Apple, así que la primera vez hay que seguir pulsando
«Abrir igualmente».

Con la misma clave se firma la lista de versiones que miran las apps de Mac, Windows y Android para actualizarse solas. Si se pierde,
hay que crear otra, y todos tendrán que instalar a mano la siguiente versión y volver a dar los permisos en el Mac.

### Crear la del Mac, una sola vez

En la Terminal del Mac:

```bash
(cd ~ && test ! -e nexodrop-firma-mac.pem && umask 077 && printf '[req]\ndistinguished_name=n\nprompt=no\nx509_extensions=e\n[n]\nCN=NexoDrop\n[e]\nbasicConstraints=critical,CA:false\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=critical,codeSigning\n' > c.cnf && openssl req -x509 -newkey rsa:4096 -sha256 -nodes -days 10950 -config c.cnf -keyout k.pem -out c.pem && cat k.pem c.pem > nexodrop-firma-mac.pem && rm k.pem c.pem c.cnf && echo "Lista: ~/nexodrop-firma-mac.pem")
```

Guarda `nexodrop-firma-mac.pem` en tu gestor de contraseñas. Si el archivo ya existe, la orden no hace nada, para no pisarlo.

### Dar a GitHub la del Mac

1. Como la de Android, con dos cambios: se copia con `pbcopy < ~/nexodrop-firma-mac.pem` y el secreto se llama `FIRMA_MAC`.
2. Actions → Instaladores → Run workflow → `firma-mac`. Prueba la firma sin publicar nada y deja la clave pública en `clave-publica`.
3. Esa clave pública se guarda en [`apps/desktop/firma.pem`](../apps/desktop/firma.pem). Las apps la llevan dentro para saber de quién
   fiarse. Mientras esté vacío, no se actualizan solas.

Con eso, no se publica nada firmado con otra clave.

### Comprobar la del Mac

Así se ve la identidad que recuerda macOS:

```bash
codesign -d -r- /Applications/NexoDrop.app
```

Tiene que decir `identifier "app.nexo.desktop" and certificate leaf = H"…"`, con el mismo número en todas las versiones. Si dice
`cdhash`, es una sin firma fija.
