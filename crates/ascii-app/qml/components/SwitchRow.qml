import QtQuick
import AsciiWall

// A label (and an optional line under it) with a switch at the end.
Item {
    id: r
    property Scheme cs: Theme.scheme
    property string label: ""
    property string note: ""
    property bool checked: false
    signal toggled(bool on)
    width: parent ? parent.width : 300
    implicitHeight: Math.max(40, col.implicitHeight + 8)
    Column {
        id: col
        width: parent.width - 64
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
        Text { width: parent.width; text: r.label; color: r.cs.fgSurface; font.pixelSize: Theme.body; wrapMode: Text.Wrap }
        Text { width: parent.width; visible: r.note !== ""; text: r.note; color: r.cs.fgSurfaceVariant; font.pixelSize: Theme.bodySmall; wrapMode: Text.Wrap }
    }
    MSwitch {
        cs: r.cs
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        checked: r.checked
        onToggled: (on) => r.toggled(on)
    }
}
