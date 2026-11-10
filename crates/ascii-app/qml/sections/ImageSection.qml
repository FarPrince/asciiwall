import QtQuick
import AsciiWall

// The source image: which one, where it sits on the wallpaper, its tone, and blanking the dark parts.
Column {
    id: sec
    signal openRequested()
    spacing: 10

    Rectangle {
        width: parent.width
        height: 72
        radius: Theme.lg
        color: Theme.scheme.surfaceContainerHighest
        Column {
            x: 16
            width: parent.width - 32 - 48
            anchors.verticalCenter: parent.verticalCenter
            spacing: 2
            Text { width: parent.width; text: Engine.hasImage ? Engine.imageName : "No image"; elide: Text.ElideMiddle; color: Theme.scheme.fgSurface; font.pixelSize: Theme.titleSmall; font.weight: Font.DemiBold }
            Text { width: parent.width; text: Engine.hasImage ? Engine.imageInfo + " pixels" : "Open one, or drop it on the window"; color: Theme.scheme.fgSurfaceVariant; font.pixelSize: Theme.bodySmall; elide: Text.ElideRight }
        }
        IconButton {
            anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
            tonal: true
            icon: Icons.folderOpen
            tip: "Open an image (Ctrl+O)"
            onClicked: sec.openRequested()
        }
    }

    GroupTitle { text: "Placement" }
    ConnectedButtonGroup {
        segments: [{ value: "cover", label: "Fill" }, { value: "contain", label: "Fit" }, { value: "stretch", label: "Stretch" }]
        selected: Cfg.s.fit
        h: 40
        onChanged: (v) => Cfg.set("fit", v)
    }
    SettingSlider { key: "scale"; label: "Scale"; from: 0.1; to: 4; step: 0.01; decimals: 2 }
    SettingSlider { key: "offsetX"; label: "Horizontal offset"; from: -100; to: 100 }
    SettingSlider { key: "offsetY"; label: "Vertical offset"; from: -100; to: 100 }

    GroupTitle { text: "Tone" }
    SettingSlider { key: "brightness"; label: "Brightness"; from: -100; to: 100 }
    SettingSlider { key: "contrast"; label: "Contrast"; from: -100; to: 100 }
    SettingSlider { key: "gamma"; label: "Gamma"; from: 0.2; to: 3; step: 0.01; decimals: 2 }
    SettingSlider { key: "edgeBoost"; label: "Edge boost"; from: 0; to: 100 }
    SwitchRow { label: "Invert"; note: "Dark parts get the heavy characters"; checked: Cfg.s.invert; onToggled: (on) => Cfg.set("invert", on) }

    GroupTitle { text: "Shadows to black" }
    SettingSlider { key: "shadowCutoff"; label: "Cutoff"; from: 0; to: 100 }
    SettingSlider { key: "shadowSoftness"; label: "Softness"; from: 0; to: 100 }
    SwitchRow {
        label: "Show blanked cells"
        note: "Tints the cells that get no character"
        checked: Engine.view === 2
        onToggled: (on) => Engine.showView(on ? 2 : 0)
    }
}
