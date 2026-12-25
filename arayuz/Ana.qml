import QtQuick
import QtQuick.Window
import QtQuick.Effects
import peek
import org.kde.layershell as Layer

Window {
    id: kok
    property bool acik: false
    property var liste: []
    property int sira: 0
    property int ilkSira: 0
    property bool dolphin: false
    property string jeton: ""
    property int no: 0
    property var d: null                 // görünen dosya
    property bool sessiz: false
    visible: acik || perde.opacity > 0
    color: "transparent"; title: "Peek"
    flags: Qt.FramelessWindowHint | (acik ? 0 : Qt.WindowTransparentForInput)
    width: Screen.width; height: Screen.height
    Layer.Window.scope: "peek"
    Layer.Window.layer: Layer.Window.LayerOverlay
    Layer.Window.anchors: Layer.Window.AnchorLeft | Layer.Window.AnchorRight | Layer.Window.AnchorTop | Layer.Window.AnchorBottom
    Layer.Window.exclusionZone: -1
    Layer.Window.keyboardInteractivity: acik ? Layer.Window.KeyboardInteractivityExclusive : Layer.Window.KeyboardInteractivityNone

    function getir() { no++; Depo.cagir({ k: "bak", yol: liste[sira], no: no }) }
    function git(n) { const s = Math.max(0, Math.min(liste.length - 1, sira + n)); if (s !== sira) { sira = s; getir() } }
    function kapat() {
        if (!acik) return
        acik = false; no++; panel.gorundu = false
        if (dolphin && sira !== ilkSira) Depo.cagir({ k: "sec", yol: liste[sira] })
        d = null; Depo.cagir({ k: "temizle" })
    }
    function ac() { const y = liste[sira]; kapat(); Depo.cagir({ k: "ac", yol: y, jeton: jeton }); jeton = "" }
    Connections {
        target: Depo
        function onGoster(o) {
            // Aynı dosyaya ikinci kez basmak kapatır.
            if (kok.acik && kok.liste[kok.sira] === o.liste[o.sira]) return kok.kapat()
            kok.liste = o.liste; kok.sira = kok.ilkSira = o.sira; kok.dolphin = !!o.dolphin; kok.jeton = o.jeton ?? ""
            kok.acik = true; kok.getir(); tuslar.forceActiveFocus()
        }
        function onIcerik(o) { if (o.no === kok.no && kok.acik) kok.d = o }
    }
    // Üç dakika kullanılmayınca bellekte durmaz.
    Timer { running: !kok.acik; interval: 180000; onTriggered: Qt.quit() }

    Rectangle { id: perde; anchors.fill: parent; color: "#8005070d"; opacity: kok.acik ? 1 : 0; Behavior on opacity { NumberAnimation { duration: Tema.duragan ? 0 : 140 } } }
    MouseArea { anchors.fill: parent; onClicked: kok.kapat(); onWheel: w => w.accepted = true }

    Rectangle {
        id: panel
        readonly property int cubukBoyu: 62
        readonly property real enCokEn: kok.width * .86
        readonly property real enCokBoy: kok.height * .9 - cubukBoyu
        property size hedef: Qt.size(900, 640)
        property bool gorundu: false
        function olc() {
            const o = ic.item?.olcu; if (!o || !ic.item.hazir) return
            let k = Math.min(enCokEn / o.width, enCokBoy / o.height)
            if (ic.item.buyumesin) k = Math.min(k, 1)
            // Oran korunur; çok küçük resimlerde bilgi satırı sığsın diye panel daralmaz.
            hedef = Qt.size(Math.max(540, Math.round(o.width * k)), Math.max(180, Math.round(o.height * k))); gorundu = true
        }
        width: hedef.width; height: hedef.height + cubukBoyu
        x: Math.round((kok.width - width) / 2); y: Math.round((kok.height - height) / 2)
        radius: 16; color: "#11151e"
        opacity: kok.acik && gorundu ? 1 : 0; scale: kok.acik && gorundu ? 1 : .95
        Behavior on opacity { NumberAnimation { duration: Tema.duragan ? 0 : 120 } }
        Behavior on scale { NumberAnimation { duration: Tema.duragan ? 0 : 180; easing.type: Easing.OutCubic } }
        // İlk açılışta yerinde belirir, dosya değişince akarak boyut değiştirir.
        Behavior on width { enabled: panel.opacity > .5 && !Tema.duragan; NumberAnimation { duration: 240; easing.type: Easing.OutCubic } }
        Behavior on height { enabled: panel.opacity > .5 && !Tema.duragan; NumberAnimation { duration: 240; easing.type: Easing.OutCubic } }
        MouseArea { anchors.fill: parent }

        Rectangle { id: maske; anchors.fill: govde; topLeftRadius: panel.radius; topRightRadius: panel.radius; visible: false; layer.enabled: true }
        // Köşeleri yuvarlatmak için içerik maskelenir.
        Item {
            id: govde
            anchors { fill: parent; bottomMargin: panel.cubukBoyu }
            layer.enabled: true
            layer.effect: MultiEffect { maskEnabled: true; maskSource: maske; maskThresholdMin: .5; maskSpreadAtMin: 1 }
            Loader {
                id: ic
                anchors.fill: parent; active: kok.d !== null
                onLoaded: panel.olc()
                sourceComponent: Component { Icerik { d: kok.d; no: kok.no; sessiz: kok.sessiz; onHazirChanged: panel.olc(); onOlcuChanged: panel.olc(); onBuyumesinChanged: panel.olc(); opacity: hazir ? 1 : 0; Behavior on opacity { NumberAnimation { duration: Tema.duragan ? 0 : 110 } } } }
            }
        }
        Item {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 22; rightMargin: 12 } height: panel.cubukBoyu
            Yazi { id: ad; anchors.verticalCenter: parent.verticalCenter; width: Math.min(implicitWidth, parent.width - acd.width - 24 - Math.min(bl.implicitWidth + 16, 216)); text: kok.d?.ad ?? ""; elide: Text.ElideMiddle; font { pixelSize: 17; weight: Font.DemiBold } }
            Yazi { id: bl; anchors { left: ad.right; leftMargin: 16; right: acd.left; rightMargin: 16; verticalCenter: parent.verticalCenter } color: "#aab3c1"; font.pixelSize: 16; text: [kok.d?.bilgi, ic.item?.ek, kok.sessiz && ["video", "ses"].includes(kok.d?.tur) ? "ses kapalı" : ""].filter(x => x).join(", ") }
            Rectangle {
                id: acd
                anchors { right: parent.right; verticalCenter: parent.verticalCenter } width: at.implicitWidth + 28; height: 38; radius: 9; color: af.containsMouse ? "#2effffff" : "#1cffffff"
                Accessible.role: Accessible.Button; Accessible.name: "Aç"
                Yazi { id: at; anchors.centerIn: parent; text: "Enter  aç"; font.pixelSize: 15 }
                MouseArea { id: af; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: kok.ac() }
            }
        }
    }
    Item {
        id: tuslar
        focus: true
        Keys.onPressed: e => {
            e.accepted = true
            switch (e.key) {
            case Qt.Key_Space: if (!e.isAutoRepeat) kok.kapat(); break
            case Qt.Key_Escape: kok.kapat(); break
            case Qt.Key_Return: case Qt.Key_Enter: kok.ac(); break
            case Qt.Key_Right: case Qt.Key_Down: kok.git(1); break
            case Qt.Key_Left: case Qt.Key_Up: kok.git(-1); break
            case Qt.Key_PageDown: ic.item?.kaydir(1); break
            case Qt.Key_PageUp: ic.item?.kaydir(-1); break
            case Qt.Key_Home: ic.item?.kaydir(-1e6); break
            case Qt.Key_End: ic.item?.kaydir(1e6); break
            case Qt.Key_P: ic.item?.duraklat(); break
            case Qt.Key_M: kok.sessiz = !kok.sessiz; break
            default: e.accepted = false
            }
        }
    }
}
