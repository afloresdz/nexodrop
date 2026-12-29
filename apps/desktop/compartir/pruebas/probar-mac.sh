#!/usr/bin/env bash
# Instala la app de un .dmg y comparte con ella desde otra, abierta y cerrada: probar-mac.sh <NexoDrop.dmg>
# Es para las máquinas de GitHub: pone la app en Aplicaciones y la cierra.
set -uo pipefail
dmg=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
cd "$(dirname "$0")"
t=$(mktemp -d); id=app.nexo.desktop.compartir; mal=0
bien() { if eval "$2"; then echo "bien  $1"; else echo "MAL   $1"; mal=1; fi; }
esperar() { for _ in $(seq "$1"); do eval "$2" && return; sleep 1; done; return 1; }
foto() { screencapture -x "$t/f.png" && sips -Z 1100 -s format jpeg "$t/f.png" --out "$t/f.jpg" > /dev/null && echo "FOTO $1 $(base64 -i "$t/f.jpg")"; }
ventanas() { "$t/origen" ventanas; }
principal() { [[ $(ventanas) =~ (^| )10[0-9][0-9]x ]]; } # mide 1080 de ancho, o lo que dé la pantalla
encendida() { pluginkit -m -i $id | grep -q '^ *+'; }
cerrar() { pkill -x nexo-desktop; esperar 10 '! pgrep -x nexo-desktop > /dev/null'; }

sw_vers
clang -fobjc-arc -framework AppKit origen.m -o "$t/origen" || exit 1
hdiutil attach "$dmg" -readonly -nobrowse -noautoopen -mountpoint "$t/disco" -quiet && ditto "$t/disco/NexoDrop.app" /Applications/NexoDrop.app && hdiutil detach "$t/disco" -quiet || exit 1
open /Applications/NexoDrop.app
bien "la app sale al abrirla" "esperar 30 principal"
bien "NexoDrop se pone solo en el menú Compartir" "esperar 40 encendida"
echo hola > "$HOME/Documents/prueba compartir.txt"
mkdir -p "$HOME/Downloads/una carpeta"; echo x > "$HOME/Downloads/una carpeta/x"

compartir() { # <qué es> <qué se comparte>
  "$t/origen" "$2" | sed 's/^/      /'
  bien "$1" "esperar 15 '[[ \$(ventanas) == *600x384* ]]'"
  sleep 2; foto "$1"; echo "      ventanas: $(ventanas)"
}
compartir "un archivo, con la app abierta" "$HOME/Documents/prueba compartir.txt"
compartir "una carpeta, encima de lo anterior" "$HOME/Downloads/una carpeta"
compartir "un enlace, encima de lo anterior" "https://example.com/a?b=c"
cerrar; compartir "un archivo, con la app cerrada" "$HOME/Documents/prueba compartir.txt"
bien "y sin abrir la ventana de siempre" "! principal"
cerrar; compartir "un texto, con la app cerrada" "Un texto suelto"
bien "y sin abrir la ventana de siempre" "! principal"
cerrar; open /Applications/NexoDrop.app
bien "al abrirla después no queda nada de lo compartido" "esperar 20 principal && [[ \$(ventanas) != *600x384* ]]"
pluginkit -e ignore -i $id; cerrar; open /Applications/NexoDrop.app; sleep 12
bien "si la persona la quita del menú, no vuelve sola" "! encendida"
cerrar
exit $mal
