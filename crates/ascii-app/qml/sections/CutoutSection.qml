import QtQuick
import AsciiWall

// Keeping only the subject: the AI cutout, and the brush that corrects it (or works alone).
Column {
    id: sec
    signal downloadRequested()
    spacing: 10

    SwitchRow {
        label: "Cut out"
        note: "Characters only where the mask keeps the image"
        checked: Cfg.s.cutoutEnabled
        onToggled: (on) => Cfg.set("cutoutEnabled", on)
    }

    GroupTitle { text: "Auto cutout" }
    Rectangle {
        width: parent.width
        height: status.implicitHeight + 28
        radius: Theme.lg
        color: Engine.runtimeError !== "" ? Theme.scheme.errorContainer : Theme.scheme.surfaceContainerHighest
        Column {
            id: status
            x: 16; y: 14
            width: parent.width - 32
            spacing: 10
            Text {
                width: parent.width
                wrapMode: Text.Wrap
                color: Engine.runtimeError !== "" ? Theme.scheme.fgErrorContainer : Theme.scheme.fgSurface
                font.pixelSize: Theme.body
                text: Engine.runtimeError !== "" ? Engine.runtimeError
                    : Engine.downloading ? "Downloading the model… " + Math.round(Engine.downloadProgress * 100) + " %"
                    : !Engine.modelReady ? "The cutout uses an AI model that runs on this computer. It is a one-time download of about 179 MB."
                    : Engine.cutoutBusy ? "Finding the subject…"
                    : Engine.hasMatte ? "The subject has been found. Adjust it below, or correct it with the brush."
                    : "Ready. The model runs on this computer; nothing is uploaded."
            }
            AsciiProgress { visible: Engine.downloading; width: parent.width; value: Engine.downloadProgress }
            Row {
                spacing: 8
                PillButton {
                    visible: !Engine.modelReady && !Engine.downloading
                    icon: Icons.cloudDownload; text: "Download"; h: 40
                    onClicked: sec.downloadRequested()
                }
                PillButton { visible: Engine.downloading; kind: "tonal"; text: "Cancel"; h: 40; onClicked: Engine.cancelDownload() }
                PillButton {
                    visible: Engine.modelReady && !Engine.cutoutBusy
                    icon: Icons.autoFixHigh; text: Engine.hasMatte ? "Run again" : "Find the subject"; h: 40
                    enabled_: Engine.hasImage
                    onClicked: Engine.runCutout()
                }
                LoadingShape { visible: Engine.cutoutBusy; size: 36 }
                PillButton { visible: Engine.hasMatte && !Engine.cutoutBusy; kind: "text"; text: "Clear"; h: 40; onClicked: Engine.clearMatte() }
            }
        }
    }

    GroupTitle { text: "Keep" }
    ConnectedButtonGroup {
        segments: [{ value: "subject", label: "Subject" }, { value: "background", label: "Background" }, { value: "dim", label: "Dim rest" }]
        selected: Cfg.s.cutoutOutput
        h: 40
        onChanged: (v) => Cfg.set("cutoutOutput", v)
    }
    SettingSlider { visible: Cfg.s.cutoutOutput === "dim"; key: "cutoutDim"; label: "Dim by"; from: 0; to: 100 }
    SettingSlider { key: "cutoutThreshold"; label: "Threshold"; from: 0; to: 100; enabled_: Engine.hasMatte }
    SettingSlider { key: "cutoutFeather"; label: "Edge feather"; from: 0; to: 100; enabled_: Engine.hasMatte }

    GroupTitle { text: "Brush" }
    ConnectedButtonGroup {
        segments: [{ value: "", label: "Off" }, { value: "keep", label: "Keep", icon: Icons.brush }, { value: "remove", label: "Remove", icon: Icons.contentCut }]
        selected: Cfg.brush
        h: 40
        onChanged: (v) => {
            Cfg.brush = v
            if (v !== "") { Engine.showView(1); if (!Cfg.s.cutoutEnabled) Cfg.set("cutoutEnabled", true) }
        }
    }
    Text {
        width: parent.width
        wrapMode: Text.Wrap
        color: Theme.scheme.fgSurfaceVariant
        font.pixelSize: Theme.bodySmall
        text: "Paint on the preview. Strokes stay when the model is run again."
    }
    Item {
        width: parent.width
        implicitHeight: 62
        Text { text: "Brush size"; color: Theme.scheme.fgSurface; font.pixelSize: Theme.body; anchors.verticalCenter: sizeBox.verticalCenter }
        NumField { id: sizeBox; anchors.right: parent.right; value: Cfg.brushSize; onSubmit: (v) => Cfg.setPref("brushSize", Math.max(4, Math.min(600, Math.round(v)))) }
        MSlider { y: 30; width: parent.width; height: 32; from: 4; to: 600; stepSize: 1; value: Cfg.brushSize; onMoved: (v) => Cfg.setPref("brushSize", Math.round(v)) }
    }
    Row {
        spacing: 8
        PillButton { kind: "tonal"; icon: Icons.undo; text: "Undo stroke"; h: 40; enabled_: Engine.strokeCount > 0; onClicked: Engine.undoStroke() }
        PillButton { kind: "text"; text: "Clear strokes"; h: 40; enabled_: Engine.strokeCount > 0; onClicked: Engine.clearStrokes() }
    }
    SwitchRow {
        label: "Show the mask"
        note: "The image, with what is removed tinted red"
        checked: Engine.view === 1
        onToggled: (on) => Engine.showView(on ? 1 : 0)
    }
}
