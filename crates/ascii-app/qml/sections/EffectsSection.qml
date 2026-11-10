import QtQuick
import AsciiWall

// Glow, shadow, the CRT-style effects, and a picture behind the characters.
Column {
    id: sec
    signal backgroundRequested()
    spacing: 10
    readonly property string bg: Cfg.s.bgImage
    readonly property string bgKind: bg === "" ? "none" : bg === "source" ? "source" : "file"

    GroupTitle { text: "Glow"; topPadding: 0 }
    SettingSlider { key: "glowRadius"; label: "Radius"; from: 0; to: 100 }
    SettingSlider { key: "glowStrength"; label: "Strength"; from: 0; to: 200; enabled_: Cfg.s.glowRadius > 0 }

    GroupTitle { text: "Text shadow" }
    SettingSlider { key: "textShadowOpacity"; label: "Opacity"; from: 0; to: 100 }
    SettingSlider { key: "textShadowX"; label: "Offset right"; from: -50; to: 50; enabled_: Cfg.s.textShadowOpacity > 0 }
    SettingSlider { key: "textShadowY"; label: "Offset down"; from: -50; to: 50; enabled_: Cfg.s.textShadowOpacity > 0 }
    SettingSlider { key: "textShadowBlur"; label: "Blur"; from: 0; to: 50; enabled_: Cfg.s.textShadowOpacity > 0 }
    ColourField { key: "textShadowColour"; label: "Colour"; opacity: Cfg.s.textShadowOpacity > 0 ? 1 : 0.38 }
    Text {
        width: parent.width
        readonly property color a: Cfg.s.textShadowColour
        readonly property color b: Cfg.s.bgColour
        visible: Cfg.s.textShadowOpacity > 0 && Cfg.s.bgImage === ""
            && Math.abs(a.r - b.r) + Math.abs(a.g - b.g) + Math.abs(a.b - b.b) < 0.2
        text: "The shadow is almost the same colour as the background, so it will hardly show. Pick another colour."
        color: Theme.scheme.fgSurfaceVariant
        font.pixelSize: Theme.bodySmall
        wrapMode: Text.WordWrap
    }

    GroupTitle { text: "Screen" }
    SettingSlider { key: "aberration"; label: "Chromatic aberration"; from: 0; to: 20; step: 0.5; decimals: 1 }
    SettingSlider { key: "scanlines"; label: "Scanlines"; from: 0; to: 100 }
    SettingSlider { key: "scanlineSpacing"; label: "Scanline spacing"; from: 2; to: 32; enabled_: Cfg.s.scanlines > 0 }
    SettingSlider { key: "grain"; label: "Film grain"; from: 0; to: 100 }

    GroupTitle { text: "Background image" }
    ConnectedButtonGroup {
        segments: [{ value: "none", label: "None" }, { value: "source", label: "Same image" }, { value: "file", label: "File…" }]
        selected: sec.bgKind
        h: 40
        onChanged: (v) => {
            if (v === "none") Cfg.set("bgImage", "")
            else if (v === "source") Cfg.set("bgImage", "source")
            else sec.backgroundRequested()
        }
    }
    Text {
        visible: sec.bgKind === "file"
        width: parent.width
        elide: Text.ElideMiddle
        color: Theme.scheme.fgSurfaceVariant
        font.pixelSize: Theme.bodySmall
        text: sec.bg
    }
    ConnectedButtonGroup {
        visible: sec.bgKind !== "none"
        segments: [{ value: "cover", label: "Fill" }, { value: "contain", label: "Fit" }, { value: "stretch", label: "Stretch" }]
        selected: Cfg.s.bgFit
        h: 40
        onChanged: (v) => Cfg.set("bgFit", v)
    }
    SettingSlider { visible: sec.bgKind !== "none"; key: "bgScale"; label: "Scale"; from: 0.1; to: 4; step: 0.01; decimals: 2 }
    SettingSlider { visible: sec.bgKind !== "none"; key: "bgX"; label: "Horizontal offset"; from: -100; to: 100 }
    SettingSlider { visible: sec.bgKind !== "none"; key: "bgY"; label: "Vertical offset"; from: -100; to: 100 }
    SettingSlider { visible: sec.bgKind !== "none"; key: "bgBlur"; label: "Blur"; from: 0; to: 100 }
    SettingSlider { visible: sec.bgKind !== "none"; key: "bgDim"; label: "Dim"; from: 0; to: 100 }
}
