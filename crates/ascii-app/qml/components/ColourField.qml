pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Dialogs
import AsciiWall

// A colour setting: a label, a few swatches, a hex box, and "More" for the system's colour dialog.
Column {
    id: c
    property Scheme cs: Theme.scheme
    property string key: ""
    property string label: ""
    property var swatches: ["#000000", "#0a0a0f", "#e8e6e3", "#ffffff", "#7aa2f7", "#9ece6a", "#e0af68", "#f7768e", "#bb9af7"]
    readonly property string value: Cfg.s[key] !== undefined ? Cfg.s[key] : "#000000"
    width: parent ? parent.width : 300
    spacing: 8
    function put(v) {
        const m = /^#?([0-9a-fA-F]{6}|[0-9a-fA-F]{3})$/.exec(String(v).trim())
        if (m) Cfg.set(key, "#" + m[1].toLowerCase())
    }
    Item {
        width: parent.width
        height: 40
        Text { text: c.label; color: c.cs.fgSurface; font.pixelSize: Theme.body; anchors.verticalCenter: parent.verticalCenter }
        Row {
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            Rectangle {
                width: 32; height: 32; radius: 16
                anchors.verticalCenter: parent.verticalCenter
                color: c.value
                border.width: 1
                border.color: c.cs.outline
            }
            TextInputBox {
                cs: c.cs
                width: 96
                anchors.verticalCenter: parent.verticalCenter
                horizontalAlignment: Text.AlignHCenter
                topPadding: 6; bottomPadding: 6
                text: c.value
                onEditingFinished: { c.put(text); text = Qt.binding(() => c.value) }
            }
            IconButton {
                cs: c.cs
                icon: Icons.palette
                tip: "More colours"
                onClicked: { dialog.selectedColor = c.value; dialog.open() }
            }
        }
    }
    Flow {
        width: parent.width
        spacing: 6
        Repeater {
            model: c.swatches
            delegate: Item {
                id: sw
                required property string modelData
                readonly property bool on: modelData === c.value
                width: 32; height: 32
                Rectangle {
                    anchors.centerIn: parent
                    width: sw.on ? 30 : 26; height: width; radius: sw.on ? 10 : width / 2
                    color: sw.modelData
                    border.width: sw.on ? 2 : 1
                    border.color: sw.on ? c.cs.primary : c.cs.outlineVariant
                    Behavior on radius { NumberAnimation { duration: Theme.fastEffects } }
                }
                MouseArea {
                    anchors.fill: parent
                    anchors.margins: -3
                    cursorShape: Qt.PointingHandCursor
                    onClicked: c.put(sw.modelData)
                }
            }
        }
    }
    ColorDialog {
        id: dialog
        title: c.label
        onAccepted: c.put(String(selectedColor).substring(0, 7))
    }
}
