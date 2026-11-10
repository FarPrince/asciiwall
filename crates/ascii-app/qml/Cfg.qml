pragma Singleton
import QtQuick
import AsciiWall

// The settings as QML values. The Engine keeps them as one JSON string; s is that string parsed, d the defaults,
// p the app's own preferences (theme, window size, brush). Write with set(key, value).
QtObject {
    readonly property var s: JSON.parse(Engine.cfg)
    readonly property var d: JSON.parse(Engine.defaults)
    readonly property var p: JSON.parse(Engine.prefs)
    function set(key, value) { Engine.set(key, JSON.stringify(value)) }
    function pref(key, fallback) { return p[key] !== undefined ? p[key] : fallback }
    function setPref(key, value) { Engine.setPref(key, JSON.stringify(value)) }

    // what the brush does on the preview: "" (off), "keep" or "remove"; its diameter in wallpaper pixels
    property string brush: ""
    readonly property real brushSize: pref("brushSize", 80)
    // the preview shows the wallpaper pixel for pixel instead of fitted
    property bool actualSize: false
}
