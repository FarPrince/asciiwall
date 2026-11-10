import QtQuick
import AsciiWall

// A big icon, a title, a line of help and maybe a button, in the middle of an empty area.
Item {
    id: e
    property Scheme cs: Theme.scheme
    property string icon: Icons.addPhoto
    property string title: ""
    property string text: ""
    property string action: ""
    property bool lit: false // something is being dragged over the window
    signal activated()
    implicitHeight: col.implicitHeight + 64
    Column {
        id: col
        anchors.centerIn: parent
        spacing: 12
        width: Math.min(parent.width - 48, 420)
        Rectangle {
            width: 96; height: 96; radius: e.lit ? 48 : 32
            anchors.horizontalCenter: parent.horizontalCenter
            color: e.lit ? e.cs.primary : e.cs.secondaryContainer
            scale: e.lit ? 1.12 : 1
            Behavior on radius { NumberAnimation { duration: Theme.fastSpatial; easing.type: Easing.OutBack; easing.overshoot: Theme.fastOvershoot } }
            Behavior on scale { NumberAnimation { duration: Theme.fastSpatial; easing.type: Easing.OutBack; easing.overshoot: Theme.fastOvershoot } }
            Behavior on color { ColorAnimation { duration: Theme.effects } }
            Icon { anchors.centerIn: parent; icon: e.icon; size: 44; color: e.lit ? e.cs.fgPrimary : e.cs.fgSecondaryContainer }
        }
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: e.title
            color: e.cs.fgSurface
            font.pixelSize: Theme.titleLarge
            font.weight: Font.DemiBold
            wrapMode: Text.Wrap
        }
        Text {
            visible: e.text !== ""
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: e.text
            color: e.cs.fgSurfaceVariant
            font.pixelSize: Theme.body
            wrapMode: Text.Wrap
        }
        PillButton {
            visible: e.action !== ""
            cs: e.cs
            anchors.horizontalCenter: parent.horizontalCenter
            icon: Icons.folderOpen
            text: e.action
            onClicked: e.activated()
        }
    }
}
