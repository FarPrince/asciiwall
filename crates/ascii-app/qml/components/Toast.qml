import QtQuick
import AsciiWall

// A floating snackbar for a few seconds.
Rectangle {
    id: t
    property Scheme cs: Theme.scheme
    property string text: ""
    radius: Theme.lg
    color: cs.inverseSurface
    width: Math.min(460, label.implicitWidth + 32)
    height: label.implicitHeight + 28
    opacity: 0
    visible: opacity > 0
    function show(msg) { text = msg; opacity = 1; timer.restart() }
    Behavior on opacity { NumberAnimation { duration: Theme.effects } }
    Text {
        id: label
        anchors.centerIn: parent
        width: Math.min(implicitWidth, 428)
        text: t.text
        color: t.cs.fgInverseSurface
        font.pixelSize: Theme.body
        wrapMode: Text.Wrap
    }
    Timer { id: timer; interval: 3500; onTriggered: t.opacity = 0 }
}
