import QtQuick
import AsciiWall

// The heading of a group of settings inside a section.
Text {
    property Scheme cs: Theme.scheme
    width: parent ? parent.width : 300
    topPadding: 10
    color: cs.primary
    font.pixelSize: Theme.titleSmall
    font.weight: Font.DemiBold
}
