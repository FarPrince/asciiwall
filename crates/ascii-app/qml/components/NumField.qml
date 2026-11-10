import QtQuick
import QtQuick.Controls.Basic
import AsciiWall

// A small filled number box with an underline: shows [value] while not being edited and commits a typed number
// once, on Enter or when focus leaves; the owner clamps it.
TextField {
    id: f
    property Scheme cs: Theme.scheme
    property real value: 0
    property int decimals: 0
    signal submit(real v)
    width: 64
    horizontalAlignment: Text.AlignHCenter
    color: cs.fgSurface
    selectionColor: cs.primary
    selectedTextColor: cs.fgPrimary
    font.pixelSize: Theme.body
    selectByMouse: true
    topPadding: 6; bottomPadding: 6; leftPadding: 4; rightPadding: 4
    inputMethodHints: Qt.ImhFormattedNumbersOnly
    function fmt(v) { return Number(v).toFixed(decimals) }
    function commit() {
        const v = parseFloat(text.trim().replace(",", "."))
        if (!isNaN(v) && fmt(v) !== fmt(value)) submit(v)
        Qt.callLater(() => { if (!f.activeFocus) f.text = f.fmt(f.value) })
    }
    text: fmt(value)
    onValueChanged: if (!activeFocus) text = fmt(value)
    onAccepted: { commit(); focus = false }
    onActiveFocusChanged: if (!activeFocus) commit()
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
