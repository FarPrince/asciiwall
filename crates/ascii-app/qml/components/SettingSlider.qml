import QtQuick
import AsciiWall

// One numeric setting: its label, a number box and a slider. Double-click the label to go back to the default.
// [key] names the setting; the value is read from and written to the Engine.
Item {
    id: r
    property Scheme cs: Theme.scheme
    property string key: ""
    property string label: ""
    property real from: 0
    property real to: 100
    property real step: 1
    property int decimals: 0
    property bool enabled_: true
    readonly property real value: Cfg.s[key] !== undefined ? Cfg.s[key] : 0
    readonly property bool changed: Cfg.d[key] !== undefined && Math.abs(value - Cfg.d[key]) > 1e-6
    width: parent ? parent.width : 300
    implicitHeight: 62
    opacity: enabled_ ? 1 : 0.38
    function put(v) {
        const k = Math.pow(10, decimals)
        Cfg.set(key, Math.round(Math.max(from, Math.min(to, v)) * k) / k)
    }
    Text {
        id: name
        text: r.label
        color: r.cs.fgSurface
        font.pixelSize: Theme.body
        font.weight: r.changed ? Font.DemiBold : Font.Normal
        anchors.verticalCenter: box.verticalCenter
        MouseArea {
            anchors.fill: parent
            anchors.margins: -6
            enabled: r.enabled_
            cursorShape: r.changed ? Qt.PointingHandCursor : Qt.ArrowCursor
            onDoubleClicked: Engine.reset(r.key)
        }
    }
    NumField {
        id: box
        cs: r.cs
        anchors.right: parent.right
        enabled: r.enabled_
        value: r.value
        decimals: r.decimals
        onSubmit: (v) => r.put(v)
    }
    MSlider {
        cs: r.cs
        y: 30
        width: parent.width
        height: 32
        enabled: r.enabled_
        from: r.from; to: r.to; stepSize: r.step
        value: r.value
        onMoved: (v) => r.put(v)
    }
}
