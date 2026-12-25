# Peek

Quick look for KDE Plasma 6. Select a file in Dolphin, press Space, see it without opening it.

[Türkçe](README.tr.md)

- Images and GIFs, video, audio, PDF, code with highlighting, Markdown, archives, folders and fonts. Anything else shows its type and size.
- The arrow keys walk through the folder in Dolphin's own order; when you close Peek, Dolphin has the last file selected.
- Enter opens the file, Space or Esc closes. Page Up/Down scroll, P pauses, M mutes.
- Pictures inside Markdown are dropped, so looking at a file never makes a network request.

## Install

```bash
./kur.sh --bosluk
```

Installs for your user only and adds "Peek ile bak" to Dolphin's context menu. `--bosluk` also binds Space, which needs Dolphin 26.04 or newer; Dolphin's selection mode moves to Ctrl+Shift+Space. Restart Dolphin afterwards. `./kaldir.sh` puts everything back.

Needs Plasma 6 on Wayland, Rust to build, `qt6-multimedia`, and `ffmpeg`, `poppler` and `libarchive` for video, PDF and archives. The interface is in Turkish.

Peek does not start with your session. The first look starts it, and it quits after three idle minutes.

## Tests

`cargo test -p peek-cekirdek` covers the core. `testler/oturum.sh` drives the real program in an invisible KWin session (`PARCA=tur` for file types, `PARCA=dolphin` for the real Dolphin); it needs the `dene` helper from [Stash](https://github.com/oktayyavuz/stash).

## License

[GPL-3.0](LICENSE)
