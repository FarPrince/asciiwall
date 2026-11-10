import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Templates as T
import AsciiWall

// A question with Cancel and one action. With [input] it also asks for a line of text (a name).
Popup {
    id: d
    property Scheme cs: Theme.scheme
    property string title: ""
    property string text: ""
    property string accept: "OK"
    property bool input: false
    property string placeholder: ""
    property alias value: field.text
    signal accepted()
    parent: T.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    width: Math.min(480, parent ? parent.width - 48 : 480)
    padding: 24
    onOpened: if (input) { field.text = ""; field.forceActiveFocus() }
    T.Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, .32) }
    background: Rectangle { radius: Theme.xl; color: d.cs.surfaceContainerHigh }
    enter: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.fastEffects } }
    exit: Transition { NumberAnimation { property: "opacity"; from: 1; to: 0; duration: Theme.ms(90) } }
    function done() {
        if (input && field.text.trim() === "") return
        close()
        accepted()
    }
    contentItem: Column {
        spacing: 16
        Text { width: parent.width; text: d.title; color: d.cs.fgSurface; font.pixelSize: Theme.headlineSmall; font.weight: Font.DemiBold; wrapMode: Text.Wrap }
        Text { width: parent.width; visible: d.text !== ""; text: d.text; color: d.cs.fgSurfaceVariant; font.pixelSize: Theme.body; wrapMode: Text.Wrap; textFormat: Text.PlainText }
        TextInputBox { id: field; cs: d.cs; visible: d.input; width: parent.width; placeholderText: d.placeholder; onAccepted: d.done() }
        Row {
            anchors.right: parent.right
            spacing: 8
            PillButton { cs: d.cs; kind: "text"; text: "Cancel"; onClicked: d.close() }
            PillButton { cs: d.cs; kind: "filled"; text: d.accept; enabled_: !d.input || field.text.trim() !== ""; onClicked: d.done() }
        }
    }
}
