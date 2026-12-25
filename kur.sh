#!/usr/bin/env bash
# Peek'i yalnız bu kullanıcıya kurar. Yönetici yetkisi istemez.
#   ./kur.sh            kur, Dolphin'in sağ tık menüsüne ekle
#   ./kur.sh --bosluk   Dolphin'de boşluk tuşunu da Peek'e bağla (kaldırınca geri döner)
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
KIMLIK=io.github.oktayyavuz.peek
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; KOMUT="$HOME/.local/bin"; BOSLUK=0
for a in "$@"; do
  case "$a" in
    --bosluk) BOSLUK=1 ;;
    -h|--yardim|--help) sed -n '2,4p' "$0" | cut -c3-; exit 0 ;;
    *) echo "Bilinmeyen seçenek: $a" >&2; exit 2 ;;
  esac
done
eksik=()
command -v cargo >/dev/null || eksik+=("cargo (Rust)")
QML="$(qtpaths6 --query QT_INSTALL_QML 2>/dev/null || echo /usr/lib/qt6/qml)"
for m in org/kde/layershell org/kde/kirigami org/kde/syntaxhighlighting QtMultimedia; do [ -d "$QML/$m" ] || eksik+=("$m"); done
if [ ${#eksik[@]} -gt 0 ]; then
  echo "Kurulamadı, şunlar eksik:" >&2; printf '  - %s\n' "${eksik[@]}" >&2
  echo "Peek, KDE Plasma 6 (Wayland) için yazıldı: layer-shell-qt, kirigami, syntax-highlighting, qt6-multimedia." >&2; exit 1
fi
command -v ffprobe >/dev/null || echo "Not: ffmpeg yok; videoların ölçüsü ve süresi görünmeyecek."
command -v pdftoppm >/dev/null || echo "Not: poppler yok; PDF'ler açılmayacak."
command -v bsdtar >/dev/null || echo "Not: libarchive (bsdtar) yok; arşivlerin içi görünmeyecek."

# Derleme proje klasörünün dışında yapılır.
D="${PEEK_DERLEME:-}"
if [ -z "$D" ]; then mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}"; D="$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/peek-derleme.XXXXXX")"; trap 'rm -rf "$D"' EXIT; fi
echo "Derleniyor, bir iki dakika sürebilir..."
CARGO_TARGET_DIR="$D" cargo build --release --locked --quiet

[ ! -x "$KOMUT/peek" ] || "$KOMUT/peek" kapat || true
mkdir -p "$KOMUT" "$VERI/applications" "$VERI/icons/hicolor/scalable/apps" "$VERI/kio/servicemenus"
install -m755 "$D/release/peek" "$KOMUT/peek"
install -m644 simge/peek.svg "$VERI/icons/hicolor/scalable/apps/peek.svg"
sed "s|@PEEK@|$KOMUT/peek|" simge/servis.desktop > "$VERI/kio/servicemenus/$KIMLIK.desktop"
# KIO, kullanıcının eklediği menüyü ancak çalıştırılabilir işaretliyse güvenilir sayar.
chmod 755 "$VERI/kio/servicemenus/$KIMLIK.desktop"
cat > "$VERI/applications/$KIMLIK.desktop" <<T
[Desktop Entry]
Type=Application
Name=Peek
GenericName=Hızlı bakış
Comment=Dosyayı açmadan gör
Exec=$KOMUT/peek %F
Icon=peek
Terminal=false
NoDisplay=true
StartupNotify=false
T
kbuildsycoca6 >/dev/null 2>&1 || true
echo "Peek kuruldu. Dolphin'de sağ tık > Peek ile bak."
if [ $BOSLUK = 1 ]; then "$KOMUT/peek" bosluk-al && echo "Dolphin'i kapatıp açınca boşluk tuşu Peek'i açar. Seçim kipi Ctrl+Shift+Boşluk'a taşındı."; else echo "Boşluk tuşuna bağlamak için: $KOMUT/peek bosluk-al"; fi
