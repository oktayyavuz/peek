# oturum.sh içinde çalışır. PARCA=tur ya da PARCA=dolphin
bash "$(dirname "$ADIM")/ornek.sh" "$G/d" 2>/dev/null
renk() { magick "$C/$1.png" -format "%[hex:p{$2}]" info: 2>/dev/null | cut -c1-6; }
if [ "${PARCA:-tur}" = tur ]; then
  "$PEEK" "$G/d/01 resim.jpg" >"$C/peek.log" 2>&1 & P=$!; sleep 1.6; cek 01
  for n in 02 03 04 05 06 07 08; do tus sag; sleep .75; cek $n; done
  tus sol sol sol; sleep .6; tus son 2>/dev/null; sleep .4; cek 05b
  "$PEEK" "$G/d/09 klasör"; sleep .7; cek 09; tus sag; sleep .6; cek 10; tus sag; sleep .6; cek 11
  tus esc; sleep .5; cek kapali; esit "Esc kapatır" 000000 "$(renk kapali 960,540)"
  esit "geçici dosya kalmaz" "" "$(ls "$XDG_RUNTIME_DIR/peek" 2>/dev/null)"
  "$PEEK" "$G/d/06 kod.mjs"; sleep .5; "$PEEK" "$G/d/06 kod.mjs"; sleep .5; cek ikinci; esit "aynı dosya ikinci kez kapatır" 000000 "$(renk ikinci 960,540)"
  "$PEEK" "$G/d/06 kod.mjs"; sleep .5; tus enter; sleep .4; esit "Enter dosyayı açar" "$G/d/06 kod.mjs" "$(son)"
  "$PEEK" "$G/d/01 resim.jpg"; sleep .5; fare 40 40 sol; sleep .4; cek disari; esit "dışına tıklayınca kapanır" 000000 "$(renk disari 960,540)"
  "$PEEK" kapat; sleep .3; esit "kapat arka plandan çıkar" 1 "$(kill -0 $P 2>/dev/null; echo $?)"
else
  "$PEEK" bosluk-al; mkdir -p "$G/bos"; dolphin "$G/d" >"$C/dolphin.log" 2>&1 & sleep 2.6
  cek d0; tus asagi bosluk; sleep 1.6; cek d1; esit "ses paneli ilk açılışta görünür" 11151E "$(renk d1 760,500)"
  esit "Dolphin'de boşluk Peek'i açar" evet "$([ -S "$XDG_RUNTIME_DIR/peek.sock" ] && echo evet)"
  tus sag sag :300; cek d2; tus bosluk; sleep .8; cek d3
  tus bosluk; sleep .8; cek d4; tus enter; sleep .4; esit "seçim Dolphin'de son bakılana geçer" "$G/d/06 kod.mjs" "$(son)"
  cp "$G/data/kxmlgui5/dolphin/dolphinui.rc" "$C/"; : > "$C/peek.log"
fi
esit "arayüzde hata yok" "" "$(grep -E 'TypeError|ReferenceError|Error:|is not (defined|a function|a type)|Unable to assign' "$C/peek.log" | head -3)"
