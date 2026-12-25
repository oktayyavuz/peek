# Dokuz türden örnek dosya üretir: ornek.sh <klasör>
set -e; mkdir -p "$1/09 klasör/iç"; cd "$1"; F="$(fc-match -f '%{file}' 'Noto Sans')"
magick -size 1920x1080 gradient:'#ff7a59-#256d85' "01 resim.jpg"; magick -size 300x300 xc:red xc:blue -delay 20 "02 hareketli.gif"
ffmpeg -y -v error -f lavfi -i testsrc2=s=1280x720:r=30:d=6 -f lavfi -i anullsrc -shortest -pix_fmt yuv420p "03 video.mp4"
ffmpeg -y -v error -f lavfi -i anullsrc -t 8 -metadata title="Sessizlik" -metadata artist="Deneme" "04 ses.mp3"
magick -size 1240x1754 xc:white -font "$F" -pointsize 90 -fill black -gravity center -annotate 0 "Birinci sayfa" a.png; magick -size 1240x1754 xc:white -font "$F" -pointsize 90 -fill black -gravity center -annotate 0 "İkinci sayfa" b.png; magick -density 150 a.png b.png "05 belge.pdf"; rm a.png b.png
printf 'export function topla(a, b) {\n  // iki sayıyı toplar\n  const s = "ğüşıöç"\n  return a + b + 42\n}\n' > "06 kod.mjs"
printf '# Başlık\n\nBir **kalın** söz ve `kod`.\n\n- bir\n- iki\n\n![x](http://127.0.0.1:9/x.png)\n' > "07 yazı.md"
echo a > "09 klasör/dosya.txt"; bsdtar -caf "08 arşiv.zip" "09 klasör" "06 kod.mjs"
cp "$F" "10 yazı tipi.ttf"; head -c 4000 /dev/urandom > "11 bilinmeyen.bin"
