pragma ComponentBehavior: Bound
import QtQuick
import AsciiWall

// A wrapping row of filter chips for one choice out of several (too many, or too wide, for a connected group).
Flow {
    id: g
    property Scheme cs: Theme.scheme
    /// [{value, label}]
    property var options: []
    property string selected: ""
    signal changed(string value)
    width: parent ? parent.width : 300
    spacing: 8
    Repeater {
        model: g.options
        delegate: Rectangle {
            id: chip
            required property var modelData
            readonly property bool on: modelData.value === g.selected
            width: row.implicitWidth + (on ? 24 : 32)
            height: 36
            radius: Theme.sm
            color: on ? g.cs.secondaryContainer : "transparent"
            border.width: on ? 0 : 1
            border.color: g.cs.outlineVariant
            Behavior on color { ColorAnimation { duration: Theme.fastEffects } }
            StateLayer { tint: g.cs.fgSurface; hovered: ma.containsMouse; pressed: ma.pressed }
            Row {
                id: row
                anchors.centerIn: parent
                spacing: 6
                Icon { visible: chip.on; icon: Icons.check; size: 18; color: g.cs.fgSecondaryContainer; anchors.verticalCenter: parent.verticalCenter }
                Text {
                    text: chip.modelData.label
                    color: chip.on ? g.cs.fgSecondaryContainer : g.cs.fgSurfaceVariant
                    font.pixelSize: Theme.labelLarge
                    font.weight: Font.Medium
                    anchors.verticalCenter: parent.verticalCenter
                }
            }
            MouseArea {
                id: ma
                anchors.fill: parent
                anchors.margins: -2 // the chip is 36 px tall; the pointer target 40
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: g.changed(chip.modelData.value)
            }
        }
    }
}
