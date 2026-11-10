import QtQuick
import QtQuick.Shapes
import AsciiWall

// A progress bar in the Expressive manner: the finished part is a wave, the rest a flat track, with a gap between.
// The wave travels only while the window is in front and animations are wanted.
Item {
    id: p
    property Scheme cs: Theme.scheme
    /// 0..1
    property real value: 0
    implicitHeight: 16
    implicitWidth: 200
    readonly property real stroke: 4
    readonly property real waveLen: 32
    readonly property real amplitude: 3
    readonly property real done: Math.max(0, Math.min(1, value)) * width
    property real phase: 0
    NumberAnimation on phase {
        from: 0; to: 1; duration: 1300; loops: Animation.Infinite
        running: p.visible && Engine.windowActive && !Theme.reduced
    }
    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            strokeColor: p.cs.primary
            strokeWidth: p.stroke
            fillColor: "transparent"
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            PathPolyline {
                path: {
                    const pts = [], y0 = p.height / 2, end = Math.max(2, p.done - 4)
                    for (let x = 2; x <= end; x += 2)
                        pts.push(Qt.point(x, y0 + p.amplitude * Math.sin((x / p.waveLen - p.phase) * 2 * Math.PI)))
                    if (pts.length < 2) pts.push(Qt.point(2, y0), Qt.point(2.01, y0))
                    return pts
                }
            }
        }
    }
    Rectangle {
        x: Math.min(p.width, p.done + 6)
        width: Math.max(0, p.width - x)
        height: p.stroke
        y: (p.height - height) / 2
        radius: height / 2
        color: p.cs.secondaryContainer
        visible: width > 0
    }
}
