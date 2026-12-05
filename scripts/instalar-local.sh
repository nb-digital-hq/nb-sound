#!/usr/bin/env bash
# Instala NB Sound para el usuario actual en ~/.local/opt/nb-sound, sin root.
#
# Uso: scripts/instalar-local.sh            (compila el .deb nativo y lo instala)
#      SIN_COMPILAR=1 scripts/instalar-local.sh   (reutiliza el último .deb compilado)
#      NB_SOUND_DEB=<ruta.deb> scripts/instalar-local.sh
#
# Deja:
#   ~/.local/opt/nb-sound/usr/...                      (árbol usr/ del .deb)
#   ~/.local/bin/nb-sound y ~/.local/bin/fpcalc        (enlaces)
#   ~/.local/share/applications/nb-sound.desktop       (app_id de Wayland = nb-sound)
#   ~/.local/share/icons/hicolor/*/apps/nb-sound.png
# y retira el antiguo "NB Sound.desktop", que KWin no asociaba con la ventana.
# No toca los datos de la aplicación.
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
DESTINO="${NB_SOUND_DESTINO:-$HOME/.local/opt/nb-sound}"
APLICACIONES="$HOME/.local/share/applications"
ICONOS="$HOME/.local/share/icons/hicolor"
BIN="$HOME/.local/bin"

if [ -z "${NB_SOUND_DEB:-}" ]; then
  if [ -z "${SIN_COMPILAR:-}" ]; then
    (cd "$RAIZ" && pnpm tauri build --bundles deb)
  fi
  NB_SOUND_DEB="$(ls -t "$RAIZ"/src-tauri/target/release/bundle/deb/*.deb | head -1)"
fi
[ -f "$NB_SOUND_DEB" ] || { echo "No hay .deb que instalar" >&2; exit 1; }

trabajo="$(mktemp -d)"
trap 'rm -rf "$trabajo"' EXIT
(cd "$trabajo" && ar x "$NB_SOUND_DEB" && mkdir datos && tar -xf data.tar.* -C datos)
usr="$trabajo/datos/usr"
for f in bin/nb-sound bin/fpcalc "lib/NB Sound/libonnxruntime.so"; do
  [ -e "$usr/$f" ] || { echo "Falta usr/$f en el paquete" >&2; exit 1; }
done
if [ -f "$usr/share/applications/NB Sound.desktop" ]; then
  mv "$usr/share/applications/NB Sound.desktop" "$usr/share/applications/nb-sound.desktop"
fi

# Sustitución atómica de la carpeta del programa.
rm -rf "$DESTINO.nuevo"
mkdir -p "$DESTINO.nuevo"
cp -a "$usr" "$DESTINO.nuevo/usr"
rm -rf "$DESTINO.anterior"
[ -d "$DESTINO" ] && mv "$DESTINO" "$DESTINO.anterior"
mv "$DESTINO.nuevo" "$DESTINO"
rm -rf "$DESTINO.anterior"

mkdir -p "$BIN" "$APLICACIONES"
ln -sfn "$DESTINO/usr/bin/nb-sound" "$BIN/nb-sound"
ln -sfn "$DESTINO/usr/bin/fpcalc" "$BIN/fpcalc"

for tam in 32x32 128x128 256x256@2; do
  origen="$DESTINO/usr/share/icons/hicolor/$tam/apps/nb-sound.png"
  if [ -f "$origen" ]; then
    mkdir -p "$ICONOS/$tam/apps"
    cp "$origen" "$ICONOS/$tam/apps/nb-sound.png"
  fi
done
icono="$DESTINO/usr/share/icons/hicolor/256x256@2/apps/nb-sound.png"
[ -f "$icono" ] || icono="$DESTINO/usr/share/icons/hicolor/128x128/apps/nb-sound.png"

cat >"$APLICACIONES/nb-sound.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=NB Sound
Comment=Tu música local, catalogada y lista para sonar
Exec=$DESTINO/usr/bin/nb-sound
TryExec=$DESTINO/usr/bin/nb-sound
Icon=$icono
Terminal=false
Categories=AudioVideo;Audio;Music;
StartupWMClass=nb-sound
EOF
rm -f "$APLICACIONES/NB Sound.desktop"

command -v desktop-file-validate >/dev/null && desktop-file-validate "$APLICACIONES/nb-sound.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$APLICACIONES" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t -f "$ICONOS" || true
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
echo "NB Sound instalado en $DESTINO"
