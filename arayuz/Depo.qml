pragma Singleton
import QtQuick
import peek

QtObject {
    id: kok
    signal goster(var o)
    signal icerik(var o)
    signal sayfa(var o)
    function cagir(i) { Arka.cagir(JSON.stringify(i)) }
    // Arşiv ve klasör satırları için uzantıdan simge
    function simge(ad) {
        const u = ad.split(".").pop().toLowerCase()
        if (/^(jpe?g|png|webp|gif|svg|bmp|ico|avif)$/.test(u)) return "image-x-generic"
        if (/^(mp4|mkv|webm|mov|avi)$/.test(u)) return "video-x-generic"
        if (/^(mp3|flac|ogg|opus|wav|m4a)$/.test(u)) return "audio-x-generic"
        if (/^(zip|7z|rar|tar|gz|xz|zst|jar)$/.test(u)) return "application-zip"
        return u === "pdf" ? "application-pdf" : "text-x-generic"
    }
    property Connections _b: Connections { target: Arka; function onOlay(j) { const o = JSON.parse(j); if (o.o === "goster") kok.goster(o); else if (o.o === "icerik") kok.icerik(o); else if (o.o === "sayfa") kok.sayfa(o) } }
    Component.onCompleted: Arka.hazir()
}
