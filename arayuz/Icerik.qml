import QtQuick
import QtQuick.Controls.Basic as C
import QtMultimedia
import peek
import org.kde.kirigami as Kirigami
import org.kde.syntaxhighlighting as Renk

/* Tek dosyanın içeriği. Dışarıya üç şey söyler: hazır mı, doğal ölçüsü ne, bilgi satırına ek var mı. */
Item {
    id: k
    property var d                       // peek-cekirdek'ten gelen içerik
    property int no
    property bool sessiz: false
    readonly property var ic: yuk.item
    readonly property bool hazir: ic?.hazir ?? false
    readonly property size olcu: ic?.olcu ?? Qt.size(900, 700)
    readonly property bool buyumesin: ic?.buyumesin ?? false
    readonly property string ek: ic?.ek ?? ""
    function kaydir(n) { const f = ic?.kayan; if (!f) return; f.cancelFlick(); f.contentY = Math.max(f.originY, Math.min(f.originY + Math.max(0, f.contentHeight - f.height), f.contentY + n * f.height * .86)) }
    function duraklat() { ic?.duraklat?.() }

    Loader { id: yuk; anchors.fill: parent; sourceComponent: ({ resim: resim, video: ortam, ses: ortam, pdf: pdf, metin: metin, md: md, arsiv: liste, klasor: liste, yazitipi: yaziTipi })[k.d.tur] ?? diger }

    component Cubuk: C.ScrollBar { width: 10; policy: size < 1 ? C.ScrollBar.AsNeeded : C.ScrollBar.AlwaysOff; contentItem: Rectangle { radius: 5; color: "#80888888" } }
    component Kaydir: Flickable { boundsBehavior: Flickable.StopAtBounds; clip: true; C.ScrollBar.vertical: Cubuk {} }

    Component {
        id: resim
        Item {
            readonly property bool hareketli: k.d.hareketli
            readonly property Image r: hareketli ? gif : sabit
            readonly property bool hazir: r.status === Image.Ready || r.status === Image.Error
            readonly property size olcu: r.status === Image.Error ? Qt.size(560, 360) : Qt.size(r.implicitWidth, r.implicitHeight)
            readonly property bool buyumesin: true
            readonly property string adres: "file://" + k.d.yol.split("/").map(encodeURIComponent).join("/")
            // Dev fotoğraflar ekranın iki katından büyük açılmaz.
            Image { id: sabit; anchors.fill: parent; source: parent.hareketli ? "" : parent.adres; asynchronous: true; autoTransform: true; fillMode: Image.PreserveAspectFit; sourceSize: Qt.size(3840, 2160); mipmap: true }
            AnimatedImage { id: gif; anchors.fill: parent; source: parent.hareketli ? parent.adres : ""; fillMode: Image.PreserveAspectFit }
            Yazi { visible: parent.r.status === Image.Error; anchors.centerIn: parent; text: "Bu resim açılamadı"; font.pixelSize: 18 }
        }
    }
    Component {
        id: ortam
        Item {
            id: o
            readonly property bool video: k.d.tur === "video" && k.d.en > 0
            readonly property bool hazir: true
            readonly property size olcu: video ? Qt.size(k.d.en, k.d.boy) : Qt.size(640, 300)
            readonly property bool buyumesin: !video
            function duraklat() { oy.playbackState === MediaPlayer.PlayingState ? oy.pause() : oy.play() }
            MediaPlayer { id: oy; source: "file://" + k.d.yol.split("/").map(encodeURIComponent).join("/"); videoOutput: o.video ? cikis : null; loops: MediaPlayer.Infinite; audioOutput: AudioOutput { muted: k.sessiz } Component.onCompleted: play(); Component.onDestruction: stop() }
            VideoOutput { id: cikis; anchors.fill: parent; visible: o.video; fillMode: VideoOutput.PreserveAspectFit }
            Column {
                visible: !o.video; anchors.centerIn: parent; spacing: 10; width: parent.width - 80
                Kirigami.Icon { anchors.horizontalCenter: parent.horizontalCenter; width: 96; height: 96; source: "audio-mpeg" }
                Yazi { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: k.d.baslik || k.d.ad; font { pixelSize: 24; weight: Font.DemiBold } }
                Yazi { width: parent.width; horizontalAlignment: Text.AlignHCenter; visible: text !== ""; text: k.d.sanatci; opacity: .7; font.pixelSize: 18 }
            }
            MouseArea { id: f; anchors.fill: parent; hoverEnabled: true; onClicked: o.duraklat() }
            Yazi { visible: oy.error !== MediaPlayer.NoError; anchors.centerIn: parent; text: "Bu dosya oynatılamadı"; font.pixelSize: 18 }
            // Süre çubuğu: tıklayınca oraya gider.
            Item {
                anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 26
                opacity: f.containsMouse || sf.containsMouse || oy.playbackState !== MediaPlayer.PlayingState || !o.video ? 1 : 0
                Behavior on opacity { NumberAnimation { duration: 140 } }
                Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: sf.containsMouse ? 9 : 5; color: "#73000000"; Rectangle { height: parent.height; width: parent.width * (oy.duration > 0 ? oy.position / oy.duration : 0); color: "#ffffff" } }
                MouseArea { id: sf; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPressed: m => oy.position = m.x / width * oy.duration; onPositionChanged: m => { if (pressed) oy.position = Math.max(0, Math.min(1, m.x / width)) * oy.duration } }
            }
        }
    }
    Component {
        id: pdf
        Rectangle {
            id: p
            property var resimler: ({})
            property var istenen: ({})
            readonly property bool hazir: resimler[1] !== undefined
            readonly property size olcu: Qt.size(Math.round(860 * Math.max(1, Math.min(1.7, k.d.en / k.d.boy / .707))), 1010)
            readonly property bool buyumesin: true
            readonly property alias kayan: l
            readonly property string ek: k.d.sayfa > 1 && l.count ? "sayfa " + (Math.max(0, l.indexAt(l.width / 2, l.contentY + l.height / 2)) + 1) : ""
            color: "#dfe2e7"
            Connections { target: Depo; function onSayfa(o) { if (o.no !== k.no) return; const r = Object.assign({}, p.resimler); r[o.n] = o.resim ?? ""; p.resimler = r } }
            function iste(n) { if (istenen[n]) return; istenen[n] = 1; Depo.cagir({ k: "sayfa", yol: k.d.yol, n: n, no: k.no, en: 1400 }) }
            Component.onCompleted: iste(1)
            ListView {
                id: l
                anchors.fill: parent; model: k.d.sayfa; spacing: 18; clip: true; topMargin: 26; bottomMargin: 26; cacheBuffer: 900; boundsBehavior: Flickable.StopAtBounds
                C.ScrollBar.vertical: Cubuk {}
                delegate: Rectangle {
                    required property int index
                    anchors.horizontalCenter: parent?.horizontalCenter
                    width: Math.min(1100, l.width - 52); height: Math.round(width * k.d.boy / k.d.en); color: "#ffffff"
                    Component.onCompleted: p.iste(index + 1)
                    Image { anchors.fill: parent; asynchronous: true; mipmap: true; source: p.resimler[parent.index + 1] ? "file://" + p.resimler[parent.index + 1] : "" }
                }
            }
        }
    }
    Component {
        id: metin
        Rectangle {
            readonly property bool hazir: true
            readonly property size olcu: Qt.size(1040, Math.max(260, Math.min(920, yz.implicitHeight + 56)))
            readonly property bool buyumesin: true
            readonly property alias kayan: ky
            readonly property string ek: rd.definition?.name && rd.definition.name !== "None" ? rd.definition.translatedName || rd.definition.name : ""
            color: "#11151e"
            Kaydir {
                id: ky
                anchors.fill: parent; contentWidth: width; contentHeight: yz.implicitHeight + 56
                TextEdit {
                    id: yz
                    x: 34; y: 28; width: ky.width - 68; text: k.d.metin; textFormat: TextEdit.PlainText; readOnly: true; selectByMouse: true; activeFocusOnPress: false
                    wrapMode: TextEdit.Wrap; color: "#dfe3ea"; selectionColor: "#2b62f0"; selectedTextColor: "#ffffff"; tabStopDistance: 32
                    font { family: "monospace"; pixelSize: 16 }
                }
                Renk.SyntaxHighlighter { id: rd; textEdit: yz; definition: Renk.Repository.definitionForFileName(k.d.ad); theme: Renk.Repository.theme("GitHub Dark").name ? Renk.Repository.theme("GitHub Dark") : Renk.Repository.defaultTheme(Renk.Repository.DarkTheme) }
            }
        }
    }
    Component {
        id: md
        Rectangle {
            readonly property bool hazir: true
            readonly property size olcu: Qt.size(980, Math.max(300, Math.min(920, yz.implicitHeight + 88)))
            readonly property bool buyumesin: true
            readonly property alias kayan: ky
            color: "#fbfbfa"
            Kaydir {
                id: ky
                anchors.fill: parent; contentWidth: width; contentHeight: yz.implicitHeight + 88
                TextEdit {
                    id: yz
                    x: 64; y: 44; width: Math.min(760, ky.width - 128); text: k.d.metin; textFormat: TextEdit.RichText; readOnly: true; selectByMouse: true; activeFocusOnPress: false
                    wrapMode: TextEdit.Wrap; color: "#1b1f27"; selectionColor: "#2b62f0"; selectedTextColor: "#ffffff"
                    font { family: "Onest"; pixelSize: 18; weight: Font.Medium }
                    onLinkActivated: u => { if (/^https?:/.test(u)) Qt.openUrlExternally(u) }
                }
            }
        }
    }
    Component {
        id: liste
        Rectangle {
            readonly property bool hazir: true
            readonly property size olcu: Qt.size(820, Math.max(240, Math.min(860, ls.count * 42 + 28)))
            readonly property bool buyumesin: true
            readonly property alias kayan: ls
            color: "#11151e"
            Yazi { visible: ls.count === 0; anchors.centerIn: parent; text: "Bu klasör boş"; opacity: .7; font.pixelSize: 18 }
            ListView {
                id: ls
                anchors.fill: parent; topMargin: 14; bottomMargin: 14; model: k.d.liste ?? []; clip: true; boundsBehavior: Flickable.StopAtBounds
                C.ScrollBar.vertical: Cubuk {}
                delegate: Rectangle {
                    required property var modelData
                    required property int index
                    width: ls.width; height: 42; color: index % 2 ? "transparent" : "#08ffffff"
                    Kirigami.Icon { x: 22; anchors.verticalCenter: parent.verticalCenter; width: 32; height: 32; source: parent.modelData[2] ? "folder" : Depo.simge(parent.modelData[0]) }
                    Yazi { x: 66; width: parent.width - 222; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData[0]; elide: Text.ElideMiddle; font.pixelSize: 17 }
                    Yazi { anchors { right: parent.right; rightMargin: 30; verticalCenter: parent.verticalCenter } text: parent.modelData[1]; color: "#a7b0be"; font.pixelSize: 16 }
                }
            }
        }
    }
    Component {
        id: yaziTipi
        Rectangle {
            readonly property bool hazir: yt.status !== FontLoader.Loading
            readonly property size olcu: Qt.size(1000, st.implicitHeight + 100)
            readonly property bool buyumesin: true
            readonly property string ek: yt.name
            color: "#fbfbfa"
            FontLoader { id: yt; source: "file://" + k.d.yol.split("/").map(encodeURIComponent).join("/") }
            Column {
                id: st
                x: 60; y: 50; width: parent.width - 120; spacing: 20
                Repeater { model: [["Pijamalı hasta yağız şoföre çabucak güvendi", 62], ["ABCÇDEFGĞHIİJKLMNOÖPRSŞTUÜVYZ abcçdefgğhıijklmnoöprsştuüvyz", 34], ["0123456789  ₺ € $ % & @ # ? ! ( ) « »", 34], ["Pijamalı hasta yağız şoföre çabucak güvendi. The quick brown fox jumps over the lazy dog.", 20]]
                    Text { required property var modelData; width: st.width; wrapMode: Text.Wrap; text: modelData[0]; color: "#1b1f27"; font: Qt.font({ family: yt.font.family, weight: yt.font.weight, italic: yt.font.italic, pixelSize: modelData[1] }) } }
            }
        }
    }
    Component {
        id: diger
        Item {
            readonly property bool hazir: true
            readonly property size olcu: Qt.size(560, 360)
            readonly property bool buyumesin: true
            Kirigami.Icon { anchors.centerIn: parent; width: 144; height: 144; source: k.d.simge ?? "unknown"; fallback: "unknown" }
        }
    }
}
