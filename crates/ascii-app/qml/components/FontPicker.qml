pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import AsciiWall

// The font: a button that opens a searchable list of the installed monospace fonts, then the Google Fonts that can
// be downloaded (one click each, into the app's own fonts folder), and "Load font file".
Item {
    id: fp
    property Scheme cs: Theme.scheme
    width: parent ? parent.width : 300
    implicitHeight: 48
    readonly property var google: JSON.parse(Engine.gfonts)

    Rectangle {
        anchors.fill: parent
        radius: Theme.md
        color: fp.cs.surfaceContainerHighest
        StateLayer { tint: fp.cs.fgSurface; hovered: ma.containsMouse; pressed: ma.pressed }
        Text {
            x: 16
            width: parent.width - 56
            anchors.verticalCenter: parent.verticalCenter
            text: Engine.fontName
            elide: Text.ElideRight
            color: fp.cs.fgSurface
            font.pixelSize: Theme.body
            font.family: Engine.fontName
        }
        Icon { anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; icon: Icons.expandMore; color: fp.cs.fgSurfaceVariant }
        MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { search.text = ""; popup.open(); search.forceActiveFocus() } }
    }

    Popup {
        id: popup
        y: fp.height + 4
        width: fp.width
        height: Math.min(440, list.contentHeight + 76)
        padding: 8
        background: Rectangle { radius: Theme.lgPlus; color: fp.cs.surfaceContainerHigh; border.width: 1; border.color: Theme.alpha(fp.cs.outlineVariant, 0.35) }
        enter: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.fastEffects } }
        exit: Transition { NumberAnimation { property: "opacity"; from: 1; to: 0; duration: Theme.ms(90) } }
        readonly property var rows: {
            const q = search.text.trim().toLowerCase(), out = []
            const hit = n => q === "" || n.toLowerCase().indexOf(q) >= 0
            for (const f of Engine.fonts) if (hit(f)) out.push({ kind: "font", name: f })
            const more = fp.google.filter(g => !g.installed && hit(g.family))
            if (more.length) out.push({ kind: "head", name: "Google Fonts" })
            for (const g of more) out.push({ kind: "google", name: g.family, busy: g.busy })
            out.push({ kind: "file", name: "Load font file…" })
            return out
        }
        contentItem: Column {
            spacing: 8
            TextInputBox { id: search; cs: fp.cs; width: parent.width; placeholderText: "Search fonts" }
            ListView {
                id: list
                width: parent.width
                height: popup.height - 76
                clip: true
                model: popup.rows
                boundsBehavior: Flickable.StopAtBounds
                WheelScroll { view: list; reducedMotion: Theme.reduced }
                delegate: Item {
                    id: row
                    required property var modelData
                    width: list.width
                    height: modelData.kind === "head" ? 32 : 44
                    readonly property bool on: modelData.kind === "font" && modelData.name === Engine.fontName
                    Rectangle {
                        anchors.fill: parent
                        visible: row.modelData.kind !== "head"
                        radius: Theme.md
                        color: row.on ? fp.cs.secondaryContainer : "transparent"
                        StateLayer { tint: fp.cs.fgSurface; hovered: rma.containsMouse; pressed: rma.pressed }
                    }
                    Text {
                        x: 12
                        width: parent.width - 60
                        anchors.verticalCenter: parent.verticalCenter
                        text: row.modelData.name
                        elide: Text.ElideRight
                        color: row.modelData.kind === "head" ? fp.cs.primary : row.on ? fp.cs.fgSecondaryContainer : fp.cs.fgSurface
                        font.pixelSize: row.modelData.kind === "head" ? Theme.labelLarge : Theme.body
                        font.weight: row.modelData.kind === "head" ? Font.DemiBold : Font.Normal
                        font.family: row.modelData.kind === "font" ? row.modelData.name : Qt.application.font.family
                    }
                    MouseArea {
                        id: rma
                        anchors.fill: parent
                        enabled: row.modelData.kind !== "head"
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (row.modelData.kind === "font") { Cfg.set("fontFamily", row.modelData.name); popup.close() }
                            else if (row.modelData.kind === "google") { if (!row.modelData.busy) Engine.downloadFont(row.modelData.name) }
                            else { popup.close(); fileDialog.open() }
                        }
                    }
                    Icon {
                        visible: row.modelData.kind === "google" && !row.modelData.busy || row.modelData.kind === "file"
                        anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                        icon: row.modelData.kind === "file" ? Icons.folderOpen : Icons.cloudDownload
                        size: 20
                        color: fp.cs.fgSurfaceVariant
                    }
                    LoadingShape {
                        visible: row.modelData.kind === "google" && row.modelData.busy === true
                        cs: fp.cs
                        size: 22
                        anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                    }
                }
            }
        }
    }
    FileDialog {
        id: fileDialog
        title: "Load a font file"
        nameFilters: ["Fonts (*.ttf *.otf *.ttc)"]
        onAccepted: Engine.addFontFile(selectedFile.toString())
    }
}
