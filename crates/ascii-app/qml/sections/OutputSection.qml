pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Window
import AsciiWall

// The wallpaper's size, the saved sizes, how the PNG is written, text export, and the app's own look.
Column {
    id: sec
    signal saveSizeRequested()
    signal exportTextRequested()
    signal copyTextRequested()
    spacing: 10
    readonly property var sizes: JSON.parse(Engine.sizes)
    readonly property var last: Engine.lastExport !== "" ? JSON.parse(Engine.lastExport) : null

    GroupTitle { text: "Size"; topPadding: 0 }
    Row {
        spacing: 8
        NumField { width: 84; value: Cfg.s.width; onSubmit: (v) => Cfg.set("width", Math.round(v)) }
        Text { text: "×"; color: Theme.scheme.fgSurfaceVariant; font.pixelSize: Theme.titleMedium; anchors.verticalCenter: parent.verticalCenter }
        NumField { width: 84; value: Cfg.s.height; onSubmit: (v) => Cfg.set("height", Math.round(v)) }
        IconButton {
            icon: Icons.monitor
            tip: "Match this screen"
            anchors.verticalCenter: parent.verticalCenter
            onClicked: {
                Cfg.set("width", Math.round(Screen.width * Screen.devicePixelRatio))
                Cfg.set("height", Math.round(Screen.height * Screen.devicePixelRatio))
            }
        }
        IconButton { icon: Icons.add; tip: "Save this size as a preset"; anchors.verticalCenter: parent.verticalCenter; onClicked: sec.saveSizeRequested() }
    }
    // The open image's own size times a number: 1600 × 1067 at × 2 gives 3200 × 2134.
    Row {
        id: mult
        visible: Engine.hasImage && baseW > 0
        spacing: 8
        readonly property var base: Engine.imageInfo.split(" × ")
        readonly property int baseW: base.length === 2 ? parseInt(base[0]) : 0
        readonly property int baseH: base.length === 2 ? parseInt(base[1]) : 0
        readonly property real current: baseW > 0 ? Cfg.s.width / baseW : 0
        // the size above is this image's size times one number (to the nearest pixel)
        readonly property bool matches: baseW > 0 && Math.abs(Math.round(baseH * current) - Cfg.s.height) <= 1
        readonly property real most: baseW > 0 ? 16384 / Math.max(baseW, baseH) : 1
        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: "Image " + Engine.imageInfo + "  ×"
            color: Theme.scheme.fgSurfaceVariant
            font.pixelSize: Theme.body
        }
        NumField {
            objectName: "sizeMultiplier"
            width: 64
            decimals: 3
            trim: true
            blank: !mult.matches
            value: mult.current
            onSubmit: (v) => {
                const m = Math.min(Math.max(v, 0.01), mult.most)
                Cfg.set("width", Math.round(mult.baseW * m))
                Cfg.set("height", Math.round(mult.baseH * m))
            }
        }
    }
    Text {
        visible: mult.visible
        width: parent.width
        wrapMode: Text.Wrap
        color: Theme.scheme.fgSurfaceVariant
        font.pixelSize: Theme.bodySmall
        text: "Type a number to make the wallpaper that many times the image's size (up to " + (Math.floor(mult.most * 100) / 100) + ")."
    }
    // How many characters go across, whatever the size in pixels: it sets the font size to fit.
    Row {
        id: chars
        visible: Engine.hasImage && cols > 0
        spacing: 8
        readonly property var grid: Engine.gridInfo.split(" ")
        readonly property int cols: grid.length >= 3 ? parseInt(grid[0]) : 0
        readonly property int rows: grid.length >= 3 ? parseInt(grid[2]) : 0
        Text { anchors.verticalCenter: parent.verticalCenter; text: "Characters across"; color: Theme.scheme.fgSurfaceVariant; font.pixelSize: Theme.body }
        NumField {
            objectName: "columnsField"
            width: 64
            value: chars.cols
            onSubmit: (v) => Engine.setColumns(Math.round(Math.min(Math.max(v, 4), Cfg.s.width / 2)))
        }
        Text { anchors.verticalCenter: parent.verticalCenter; text: "× " + chars.rows + " down"; color: Theme.scheme.fgSurfaceVariant; font.pixelSize: Theme.body }
    }
    Text {
        visible: chars.visible
        width: parent.width
        wrapMode: Text.Wrap
        color: Theme.scheme.fgSurfaceVariant
        font.pixelSize: Theme.bodySmall
        text: "More characters means a smaller font (now " + (Math.round(Cfg.s.fontSize * 10) / 10) + "). Each character is a whole number of pixels wide, so you get the nearest count that fits."
    }
    Column {
        width: parent.width
        spacing: 2
        Repeater {
            model: sec.sizes
            delegate: Item {
                id: row
                required property var modelData
                required property int index
                readonly property bool on: modelData.w === Cfg.s.width && modelData.h === Cfg.s.height
                width: sec.width
                height: 44
                Rectangle {
                    anchors.fill: parent
                    topLeftRadius: row.index === 0 ? Theme.lg : Theme.xs; topRightRadius: topLeftRadius
                    bottomLeftRadius: row.index === sec.sizes.length - 1 ? Theme.lg : Theme.xs; bottomRightRadius: bottomLeftRadius
                    color: row.on ? Theme.scheme.secondaryContainer : Theme.scheme.surfaceContainerHighest
                    Behavior on color { ColorAnimation { duration: Theme.fastEffects } }
                }
                Rectangle {
                    anchors.fill: parent
                    radius: Theme.xs
                    color: Theme.scheme.fgSurface
                    opacity: ma.pressed ? 0.12 : ma.containsMouse ? 0.08 : 0
                }
                MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: Engine.applySize(row.index) }
                Text {
                    x: 16
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.name
                    color: row.on ? Theme.scheme.fgSecondaryContainer : Theme.scheme.fgSurface
                    font.pixelSize: Theme.body
                    font.weight: Font.Medium
                }
                Text {
                    anchors.right: del.left; anchors.rightMargin: 4
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.w + " × " + row.modelData.h
                    color: row.on ? Theme.scheme.fgSecondaryContainer : Theme.scheme.fgSurfaceVariant
                    font.pixelSize: Theme.bodySmall
                }
                IconButton {
                    id: del
                    anchors.right: parent.right; anchors.rightMargin: 2; anchors.verticalCenter: parent.verticalCenter
                    icon: Icons.close; iconSize: 18
                    tip: "Delete this preset"
                    onClicked: Engine.deleteSize(row.index)
                }
            }
        }
    }
    PillButton { kind: "text"; icon: Icons.refresh; text: "Restore default sizes"; h: 40; onClicked: Engine.restoreSizes() }

    GroupTitle { text: "PNG compression" }
    ChoiceChips {
        options: [{ value: "none", label: "None" }, { value: "fast", label: "Fast" }, { value: "balanced", label: "Balanced" }, { value: "smallest", label: "Smallest" }]
        selected: Cfg.s.pngCompression
        onChanged: (v) => Cfg.set("pngCompression", v)
    }
    Text {
        width: parent.width
        wrapMode: Text.Wrap
        color: Theme.scheme.fgSurfaceVariant
        font.pixelSize: Theme.bodySmall
        text: "Every level gives the same lossless picture. None saves at once and is the largest; Smallest takes the longest."
              + (sec.last ? "\nLast export: " + sec.last.size + " in " + sec.last.seconds.toFixed(2) + " s (" + sec.last.level + ")." : "")
    }

    GroupTitle { text: "Text" }
    Row {
        spacing: 8
        PillButton { kind: "tonal"; icon: Icons.fileDownload; text: "Export .txt"; h: 40; enabled_: Engine.hasImage; onClicked: sec.exportTextRequested() }
        PillButton { kind: "tonal"; icon: Icons.contentCopy; text: "Copy"; h: 40; enabled_: Engine.hasImage; onClicked: sec.copyTextRequested() }
    }

    GroupTitle { text: "App theme" }
    ConnectedButtonGroup {
        segments: [{ value: "system", label: "System" }, { value: "light", label: "Light", icon: Icons.lightMode }, { value: "dark", label: "Dark", icon: Icons.darkMode }]
        selected: Cfg.pref("theme", "system")
        h: 40
        onChanged: (v) => Cfg.setPref("theme", v)
    }
    SwitchRow {
        label: "Match the image"
        note: "Takes the app's colours from the open image instead of the desktop's accent"
        checked: Cfg.pref("accentMode", "desktop") === "image"
        onToggled: (on) => Cfg.setPref("accentMode", on ? "image" : "desktop")
    }
}
