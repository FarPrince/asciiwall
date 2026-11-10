pragma ComponentBehavior: Bound
import QtCore
import QtQuick
import QtQuick.Window
import QtQuick.Dialogs
import AsciiWall

// The window: the navigation rail and the controls on the left as one group, the preview on the right, and under
// the preview the styles, the size readout and Export.
Window {
    id: win
    width: Cfg.pref("winW", 1320)
    height: Cfg.pref("winH", 840)
    minimumWidth: 960
    minimumHeight: 600
    visible: true
    title: Engine.hasImage ? Engine.imageName + " — AsciiWall" : "AsciiWall"
    color: Theme.scheme.surface

    property string section: "image"
    /// The preview alone, on the whole screen
    property bool full: false
    readonly property var sections: [
        { key: "image", label: "Image", icon: Icons.image, title: "Image" },
        { key: "characters", label: "Characters", icon: Icons.textFields, title: "Characters" },
        { key: "colour", label: "Colour", icon: Icons.palette, title: "Colour" },
        { key: "cutout", label: "Cutout", icon: Icons.contentCut, title: "Cutout" },
        { key: "effects", label: "Effects", icon: Icons.blurOn, title: "Effects" },
        { key: "output", label: "Output", icon: Icons.wallpaper, title: "Output" }]
    readonly property var styles: JSON.parse(Engine.presets)

    function setFull(on) {
        full = on
        visibility = on ? Window.FullScreen : Window.Windowed
    }
    function exportPng() {
        if (!Engine.hasImage || Engine.exporting) return
        saveDialog(exportDialogC, "png")
    }
    // A new dialog each time: Qt's portal dialog keeps the first file name it was ever given, so a reused
    // one suggests that name for every later export.
    function saveDialog(component, ext) {
        const d = component.createObject(win, { currentFolder: folderUrl(), selectedFile: folderUrl() + "/" + Engine.defaultExportName(ext) })
        d.accepted.connect(() => d.destroy())
        d.rejected.connect(() => d.destroy())
        d.open()
    }
    function folderUrl() {
        const dir = Cfg.pref("exportDir", "")
        return dir !== "" ? "file://" + dir : StandardPaths.writableLocation(StandardPaths.PicturesLocation).toString()
    }

    Component.onCompleted: {
        Engine.setSystemDark(Qt.styleHints.colorScheme === Qt.Dark)
        Engine.setActive(active)
        // "asciiwall picture.jpg", which is also how the desktop's Open With starts it
        const args = Qt.application.arguments
        if (args.length === 2 && !args[1].startsWith("-")) Engine.openImage(args[1])
    }
    onActiveChanged: Engine.setActive(active)
    Connections {
        target: Qt.styleHints
        function onColorSchemeChanged() { Engine.setSystemDark(Qt.styleHints.colorScheme === Qt.Dark) }
    }
    onClosing: {
        if (!full) { Cfg.setPref("winW", width); Cfg.setPref("winH", height) }
        Engine.flush()
    }
    // settings are written a moment after the last change, not on every step of a drag
    Timer { id: saver; interval: 1200; onTriggered: Engine.flush() }
    Connections {
        target: Engine
        function onCfgChanged() { saver.restart() }
        function onPrefsChanged() { saver.restart() }
        function onPresetsChanged() { saver.restart() }
        function onSizesChanged() { saver.restart() }
        function onToastRevChanged() { toast.show(Engine.toastText) }
    }

    Shortcut { sequences: [StandardKey.Open]; onActivated: openDialog.open() }
    Shortcut { sequence: "Ctrl+E"; onActivated: win.exportPng() }
    Shortcut { sequences: [StandardKey.Undo]; enabled: Engine.strokeCount > 0; onActivated: Engine.undoStroke() }
    Shortcut { sequence: "F11"; onActivated: win.setFull(!win.full) }
    Shortcut { sequence: "Escape"; enabled: win.full; onActivated: win.setFull(false) }

    // the window's own colour again as an item, so a screenshot of the contents has it too
    Rectangle { anchors.fill: parent; color: Theme.scheme.surface }

    // ── left: rail and controls, one tonal group ──
    Rectangle {
        id: side
        visible: !win.full
        x: 8; y: 8
        width: 432
        height: parent.height - 16
        radius: Theme.xl
        color: Theme.scheme.surfaceContainerLow

        AsciiNavRail {
            id: rail
            objectName: "rail"
            height: parent.height
            items: win.sections
            selected: win.section
            onPicked: (k) => win.section = k
        }
        Item {
            id: pane
            x: rail.width
            width: parent.width - rail.width
            height: parent.height
            Text {
                id: heading
                x: 12; y: 20
                text: (win.sections.find(s => s.key === fade.shown) || win.sections[0]).title
                color: Theme.scheme.fgSurface
                font.pixelSize: Theme.titleLarge
                font.weight: Font.DemiBold
                opacity: holder.opacity
            }
            Flickable {
                id: scroll
                x: 0; y: 64
                width: parent.width
                height: parent.height - 64
                contentWidth: width
                contentHeight: holder.height + 40
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                WheelScroll { view: scroll; reducedMotion: Theme.reduced }
                Item {
                    id: holder
                    x: 12
                    y: fade.lift
                    width: scroll.width - 28
                    height: loader.height
                    Loader {
                        id: loader
                        width: parent.width
                        sourceComponent: fade.shown === "characters" ? charactersC : fade.shown === "colour" ? colourC
                            : fade.shown === "cutout" ? cutoutC : fade.shown === "effects" ? effectsC
                            : fade.shown === "output" ? outputC : imageC
                    }
                }
            }
            FadeThrough {
                id: fade
                target: holder
                key: win.section
                instant: Theme.reduced
                shown: "image"
                onSwap: scroll.contentY = 0
            }
        }
    }
    Component { id: imageC; ImageSection { onOpenRequested: openDialog.open() } }
    Component { id: charactersC; CharactersSection {} }
    Component { id: colourC; ColourSection {} }
    Component { id: cutoutC; CutoutSection { onDownloadRequested: downloadConfirm.open() } }
    Component { id: effectsC; EffectsSection { onBackgroundRequested: bgDialog.open() } }
    Component {
        id: outputC
        OutputSection {
            onSaveSizeRequested: sizeName.open()
            onExportTextRequested: win.saveDialog(textDialogC, "txt")
            onCopyTextRequested: {
                clip.text = Engine.text()
                clip.selectAll()
                clip.copy()
                clip.text = ""
                toast.show("Copied the text")
            }
        }
    }
    TextEdit { id: clip; visible: false }

    // ── right: the preview ──
    Rectangle {
        id: stage
        x: win.full ? 0 : side.x + side.width + 8
        y: win.full ? 0 : 8
        width: parent.width - x - (win.full ? 0 : 8)
        height: parent.height - y - (win.full ? 0 : bar.height + 16)
        radius: win.full ? 0 : Theme.xl
        color: win.full ? "black" : Theme.scheme.surfaceContainerLowest
        clip: true

        readonly property real pad: win.full ? 0 : 16
        readonly property real dpr: Screen.devicePixelRatio
        readonly property real aw: width - 2 * pad
        readonly property real ah: height - 2 * pad
        readonly property real k: Math.min(aw / Cfg.s.width, ah / Cfg.s.height)
        // the fitted size, on whole device pixels so the frame is shown pixel for pixel
        readonly property real fw: Math.max(1, Math.round(Cfg.s.width * k * dpr)) / dpr
        readonly property real fh: Math.max(1, Math.round(Cfg.s.height * k * dpr)) / dpr

        Flickable {
            id: view
            x: stage.pad; y: stage.pad
            width: stage.aw
            height: stage.ah
            clip: true
            visible: Engine.hasImage
            contentWidth: Math.max(width, pv.width)
            contentHeight: Math.max(height, pv.height)
            interactive: Cfg.actualSize && Cfg.brush === ""
            boundsBehavior: Flickable.StopAtBounds
            PreviewItem {
                id: pv
                objectName: "preview"
                width: Cfg.actualSize ? Cfg.s.width / stage.dpr : stage.fw
                height: Cfg.actualSize ? Cfg.s.height / stage.dpr : stage.fh
                x: (view.contentWidth - width) / 2
                y: (view.contentHeight - height) / 2
                function report() { Engine.setPreviewSize(Math.round(width * stage.dpr), Math.round(height * stage.dpr)) }
                onWidthChanged: report()
                onHeightChanged: report()
                Component.onCompleted: report()

                // the brush
                MouseArea {
                    id: brush
                    anchors.fill: parent
                    enabled: Cfg.brush !== ""
                    visible: enabled
                    hoverEnabled: true
                    cursorShape: Qt.BlankCursor
                    preventStealing: true
                    onPressed: (m) => Engine.strokeBegin(m.x, m.y, pv.width, pv.height, Cfg.brush === "keep", Cfg.brushSize)
                    onPositionChanged: (m) => { if (pressed) Engine.strokeTo(m.x, m.y, pv.width, pv.height) }
                    onReleased: Engine.strokeEnd()
                    onCanceled: Engine.strokeEnd()
                    Rectangle {
                        visible: brush.containsMouse
                        readonly property real d: Math.max(4, Cfg.brushSize * pv.width / Cfg.s.width)
                        x: brush.mouseX - d / 2
                        y: brush.mouseY - d / 2
                        width: d; height: d; radius: d / 2
                        color: "transparent"
                        border.width: 2
                        border.color: Cfg.brush === "keep" ? "#ffffff" : "#ff5a6e"
                        Rectangle { anchors.fill: parent; anchors.margins: 2; radius: width / 2; color: "transparent"; border.width: 1; border.color: Qt.rgba(0, 0, 0, .6) }
                    }
                }
            }
        }

        EmptyState {
            anchors.fill: parent
            visible: !Engine.hasImage
            lit: drop.containsDrag
            title: drop.containsDrag ? "Drop it" : "Open an image"
            text: "PNG, JPEG, WebP, BMP or TIFF. Drop one anywhere on the window."
            action: "Open image"
            onActivated: openDialog.open()
        }

        // working: shown only when a render or an export takes long enough to notice
        LoadingShape {
            x: 20; y: 20
            size: 32
            property bool on: Engine.busy || Engine.exporting || Engine.cutoutBusy
            property bool late: false
            onOnChanged: { late = false; if (on) lateTimer.restart(); else lateTimer.stop() }
            Timer { id: lateTimer; interval: 350; onTriggered: parent.late = true }
            visible: on && late && Engine.hasImage
        }

        Row {
            anchors.right: parent.right; anchors.rightMargin: 12
            y: 12
            spacing: 4
            visible: Engine.hasImage
            Rectangle {
                width: tools.width + 8; height: 48; radius: 24
                color: Theme.alpha(Theme.scheme.surfaceContainerHigh, 0.92)
                Row {
                    id: tools
                    x: 4; y: 4
                    IconButton {
                        objectName: "zoomButton"
                        icon: Cfg.actualSize ? Icons.fitScreen : Icons.zoomIn
                        toggled: Cfg.actualSize
                        tip: Cfg.actualSize ? "Fit to the window" : "Actual size (100 %)"
                        onClicked: Cfg.actualSize = !Cfg.actualSize
                    }
                    IconButton {
                        icon: Icons.layers
                        toggled: Engine.view === 1
                        tip: "Show the cutout mask"
                        onClicked: Engine.showView(Engine.view === 1 ? 0 : 1)
                    }
                    IconButton {
                        icon: win.full ? Icons.fullscreenExit : Icons.fullscreen
                        tip: win.full ? "Leave full screen (Esc)" : "Full screen (F11)"
                        onClicked: win.setFull(!win.full)
                    }
                }
            }
        }
    }

    // ── under the preview: styles, readout, export ──
    Item {
        id: bar
        visible: !win.full
        x: stage.x
        y: parent.height - height - 8
        width: stage.width
        height: 72

        ListView {
            id: tiles
            objectName: "styles"
            x: 0
            width: parent.width - right.width - 16
            height: parent.height
            orientation: ListView.Horizontal
            spacing: 8
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            WheelScroll { view: tiles; horizontal: true; reducedMotion: Theme.reduced }
            model: win.styles
            delegate: Item {
                id: tile
                required property var modelData
                required property int index
                width: Math.max(112, label.implicitWidth + 56)
                height: tiles.height
                Card {
                    anchors.fill: parent
                    anchors.margins: 2
                    radius: Theme.lg
                    color: Theme.scheme.surfaceContainerHigh
                    onClicked: Engine.applyPreset(tile.index)
                    Text {
                        id: label
                        x: 16
                        anchors.verticalCenter: parent.verticalCenter
                        text: tile.modelData.name
                        color: Theme.scheme.fgSurface
                        font.pixelSize: Theme.labelLarge
                        font.weight: Font.DemiBold
                    }
                }
                IconButton {
                    anchors.right: parent.right; anchors.rightMargin: 4; anchors.verticalCenter: parent.verticalCenter
                    w: 32; h: 32
                    icon: Icons.close; iconSize: 16
                    tip: "Delete this style"
                    onClicked: Engine.deletePreset(tile.index)
                }
            }
            footer: Row {
                height: tiles.height
                leftPadding: 8
                spacing: 2
                IconButton { anchors.verticalCenter: parent.verticalCenter; icon: Icons.add; tip: "Save the current look as a style"; onClicked: styleName.open() }
                IconButton { anchors.verticalCenter: parent.verticalCenter; icon: Icons.refresh; tip: "Restore the default styles"; onClicked: Engine.restorePresets() }
            }
        }
        Row {
            id: right
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            spacing: 16
            Column {
                anchors.verticalCenter: parent.verticalCenter
                spacing: 2
                Text {
                    anchors.right: parent.right
                    text: Cfg.s.width + " × " + Cfg.s.height
                    color: Theme.scheme.fgSurface
                    font.pixelSize: Theme.titleSmall
                    font.weight: Font.DemiBold
                }
                Text {
                    anchors.right: parent.right
                    text: Engine.gridInfo
                    color: Theme.scheme.fgSurfaceVariant
                    font.pixelSize: Theme.bodySmall
                }
            }
            PillButton {
                objectName: "exportButton"
                anchors.verticalCenter: parent.verticalCenter
                h: 56
                icon: Icons.fileDownload
                text: Engine.exporting ? "Saving…" : "Export PNG"
                enabled_: Engine.hasImage && !Engine.exporting
                onClicked: win.exportPng()
            }
        }
    }

    DropArea {
        id: drop
        anchors.fill: parent
        onDropped: (d) => { if (d.hasUrls && d.urls.length > 0) Engine.openImage(d.urls[0].toString()) }
    }

    Toast {
        id: toast
        z: 10
        x: stage.x + (stage.width - width) / 2
        y: parent.height - height - (win.full ? 24 : bar.height + 32)
    }

    // ── dialogs ──
    FileDialog {
        id: openDialog
        title: "Open an image"
        nameFilters: ["Images (*.png *.jpg *.jpeg *.webp *.bmp *.tif *.tiff)", "All files (*)"]
        onAccepted: Engine.openImage(selectedFile.toString())
    }
    FileDialog {
        id: bgDialog
        title: "Choose a background image"
        nameFilters: ["Images (*.png *.jpg *.jpeg *.webp *.bmp *.tif *.tiff)", "All files (*)"]
        onAccepted: Engine.openBackground(selectedFile.toString())
    }
    Component {
        id: exportDialogC
        FileDialog {
            title: "Export the wallpaper"
            fileMode: FileDialog.SaveFile
            defaultSuffix: "png"
            nameFilters: ["PNG image (*.png)"]
            onAccepted: Engine.exportPng(selectedFile.toString())
        }
    }
    Component {
        id: textDialogC
        FileDialog {
            title: "Export the characters as text"
            fileMode: FileDialog.SaveFile
            defaultSuffix: "txt"
            nameFilters: ["Text (*.txt)"]
            onAccepted: Engine.exportText(selectedFile.toString())
        }
    }
    ConfirmDialog {
        id: downloadConfirm
        title: "Download the cutout model?"
        text: "File: isnet-general-use.onnx\nSize: 178,648,008 bytes (about 179 MB)\nFrom: github.com/danielgatis/rembg (release “v0.0.0”, its model storage)\nTo: ~/.local/share/asciiwall/models\n\nIt is checked against known checksums before it is used, and it runs only on this computer."
        accept: "Download"
        onAccepted: Engine.downloadModel()
    }
    ConfirmDialog {
        id: styleName
        title: "Save this look as a style"
        input: true
        placeholder: "Name"
        accept: "Save"
        onAccepted: Engine.savePreset(value)
    }
    ConfirmDialog {
        id: sizeName
        title: "Save " + Cfg.s.width + " × " + Cfg.s.height + " as a size"
        input: true
        placeholder: "Name"
        accept: "Save"
        onAccepted: Engine.saveSize(value)
    }
}
