pragma Singleton
import QtQuick

// Material Icons code points, as the characters themselves. Every one must exist in the bundled Round font
// (assets/MaterialIconsRound-Regular.otf, version 4.0.0, which lacks newer icons); tools/check-icons.py checks that.
QtObject {
    readonly property string add: ""
    readonly property string addPhoto: ""
    readonly property string aspectRatio: ""
    readonly property string autoFixHigh: ""
    readonly property string blurOn: ""
    readonly property string bookmarkAdd: ""
    readonly property string brush: ""
    readonly property string check: ""
    readonly property string checkCircle: ""
    readonly property string close: ""
    readonly property string cloudDownload: ""
    readonly property string contentCopy: ""
    readonly property string contentCut: ""
    readonly property string darkMode: ""   // brightness_2: Fedora's font has no dark_mode
    readonly property string error: ""
    readonly property string expandMore: ""
    readonly property string fileDownload: ""
    readonly property string fitScreen: ""
    readonly property string folderOpen: ""
    readonly property string fullscreen: ""
    readonly property string fullscreenExit: ""
    readonly property string image: ""
    readonly property string info: ""
    readonly property string layers: ""
    readonly property string lightMode: ""  // wb_sunny: nor light_mode
    readonly property string monitor: ""    // desktop_windows
    readonly property string palette: ""
    readonly property string refresh: ""
    readonly property string search: ""
    readonly property string textFields: ""
    readonly property string trash: ""
    readonly property string tune: ""
    readonly property string undo: ""
    readonly property string wallpaper: ""
    readonly property string zoomIn: ""
}
