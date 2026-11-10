import QtQuick
import QtQuick.Controls.Basic
import AsciiWall

// A filled text field with an underline, for names, hex colours and character sets.
TextField {
    id: f
    property Scheme cs: Theme.scheme
    color: cs.fgSurface
    placeholderTextColor: Theme.alpha(cs.fgSurfaceVariant, 0.7)
    selectionColor: cs.primary
    selectedTextColor: cs.fgPrimary
    font.pixelSize: Theme.body
    selectByMouse: true
    topPadding: 10; bottomPadding: 10; leftPadding: 12; rightPadding: 12
    background: Item {
        Rectangle { anchors.fill: parent; topLeftRadius: Theme.xs; topRightRadius: Theme.xs; color: f.cs.surfaceContainerHighest }
        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: f.activeFocus ? 2 : 1
            color: f.activeFocus ? f.cs.primary : f.cs.fgSurfaceVariant
        }
    }
}
