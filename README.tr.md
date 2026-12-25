# Peek

KDE Plasma 6 için hızlı bakış. Dolphin'de dosyayı seç, boşluğa bas, açmadan gör.

[English](README.md)

- Resim ve GIF, video, ses, PDF, renkli kod, Markdown, arşiv, klasör ve yazı tipi. Kalanların türü ve boyutu görünür.
- Oklar klasörü Dolphin'in kendi sırasıyla gezer; Peek'i kapatınca Dolphin'de son baktığın dosya seçili olur.
- Enter dosyayı açar, Boşluk ya da Esc kapatır. Page Up/Down kaydırır, P duraklatır, M sesi kapatır.
- Markdown içindeki resimler atılır; bir dosyaya bakmak internete istek göndermez.

## Kurulum

```bash
./kur.sh --bosluk
```

Yalnız senin kullanıcına kurulur, Dolphin'in sağ tık menüsüne "Peek ile bak" ekler. `--bosluk` boşluk tuşunu da bağlar (Dolphin 26.04 ya da yenisi gerekir); Dolphin'in seçim kipi Ctrl+Shift+Boşluk'a taşınır. Sonra Dolphin'i kapatıp aç. `./kaldir.sh` her şeyi geri alır.

Wayland üzerinde Plasma 6, derlemek için Rust, `qt6-multimedia`; video, PDF ve arşivler için `ffmpeg`, `poppler` ve `libarchive` ister.

Peek oturumla başlamaz. İlk bakışta açılır, üç dakika kullanılmazsa kendiliğinden kapanır.

## Testler

`cargo test -p peek-cekirdek` çekirdeği dener. `testler/oturum.sh` programı görünmez bir KWin oturumunda gerçekten kullanır (dosya türleri için `PARCA=tur`, gerçek Dolphin için `PARCA=dolphin`); [Stash](https://github.com/oktayyavuz/stash)'teki `dene` yardımcısını ister.

## Lisans

[GPL-3.0](LICENSE)
