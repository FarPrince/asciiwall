import QtQuick
import AsciiWall

// A Material icon from the icon font.
Text {
    property string icon: ""
    property real size: 24
    text: icon
    font.family: Theme.iconFont
    font.pixelSize: size
    width: size
    height: size
    horizontalAlignment: Text.AlignHCenter
    verticalAlignment: Text.AlignVCenter
    renderType: Text.QtRendering
}
