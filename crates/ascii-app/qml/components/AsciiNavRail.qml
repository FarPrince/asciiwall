pragma ComponentBehavior: Bound
import QtQuick
import AsciiWall

// The navigation rail: one destination per group of settings. The pill behind the selected icon springs to it.
Item {
    id: rail
    property Scheme cs: Theme.scheme
    /// [{key, label, icon}]
    property var items: []
    property string selected: ""
    signal picked(string key)
    implicitWidth: 80
    readonly property int index: Math.max(0, items.findIndex(i => i.key === selected))
    readonly property real pitch: 68
    Rectangle {
        id: pill
        x: (rail.width - width) / 2
        y: 16 + rail.index * rail.pitch
        width: 56; height: 32; radius: 16
        color: rail.cs.secondaryContainer
        Behavior on y { NumberAnimation { duration: Theme.spatial; easing.type: Easing.OutBack; easing.overshoot: Theme.overshoot } }
    }
    Repeater {
        model: rail.items
        delegate: Item {
            id: it
            required property var modelData
            required property int index
            readonly property bool on: index === rail.index
            y: 12 + index * rail.pitch
            width: rail.width
            height: rail.pitch
            Rectangle {
                x: (parent.width - 56) / 2; y: 4
                width: 56; height: 32; radius: 16
                color: rail.cs.fgSurface
                opacity: ma.pressed ? 0.12 : ma.containsMouse && !it.on ? 0.08 : 0
                Behavior on opacity { NumberAnimation { duration: Theme.fastEffects } }
            }
            Icon {
                x: (parent.width - 24) / 2; y: 8
                icon: it.modelData.icon
                color: it.on ? rail.cs.fgSecondaryContainer : rail.cs.fgSurfaceVariant
            }
            Text {
                y: 40
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                text: it.modelData.label
                color: it.on ? rail.cs.fgSurface : rail.cs.fgSurfaceVariant
                font.pixelSize: Theme.bodySmall
                font.weight: it.on ? Font.DemiBold : Font.Medium
            }
            MouseArea {
                id: ma
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: rail.picked(it.modelData.key)
            }
        }
    }
}
