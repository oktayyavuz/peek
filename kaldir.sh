#!/usr/bin/env bash
# Peek'i kaldırır, boşluk tuşunu Dolphin'in seçim kipine geri verir.
set -euo pipefail
KIMLIK=io.github.oktayyavuz.peek
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; KOMUT="$HOME/.local/bin"
if [ -x "$KOMUT/peek" ]; then "$KOMUT/peek" kapat || true; "$KOMUT/peek" bosluk-birak || true; fi
rm -f "$KOMUT/peek" "$VERI/applications/$KIMLIK.desktop" "$VERI/kio/servicemenus/$KIMLIK.desktop" "$VERI/icons/hicolor/scalable/apps/peek.svg"
kbuildsycoca6 >/dev/null 2>&1 || true
echo "Peek kaldırıldı. Dolphin'i kapatıp açınca boşluk eski işine döner."
