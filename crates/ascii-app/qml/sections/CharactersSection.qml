import QtQuick
import AsciiWall

// The text: font, size, and which characters stand for which brightness.
Column {
    spacing: 10

    GroupTitle { text: "Font"; topPadding: 0 }
    FontPicker {}
    SwitchRow { label: "Bold"; checked: Cfg.s.bold; onToggled: (on) => Cfg.set("bold", on) }
    SettingSlider { key: "fontSize"; label: "Font size"; from: 1; to: 120; step: 1 }
    SettingSlider { key: "lineHeight"; label: "Line height"; from: 0.6; to: 2.5; step: 0.05; decimals: 2 }

    GroupTitle { text: "Character set" }
    ChoiceChips {
        options: [
            { value: "simple", label: "Simple" }, { value: "dense", label: "Dense" }, { value: "blocks", label: "Blocks" },
            { value: "braille", label: "Braille" }, { value: "binary", label: "Binary" }, { value: "custom", label: "Custom" }]
        selected: Cfg.s.charset
        onChanged: (v) => Cfg.set("charset", v)
    }
    TextInputBox {
        visible: Cfg.s.charset === "custom"
        width: parent.width
        font.family: Engine.fontName
        placeholderText: "Your characters, in any order"
        text: Cfg.s.customChars
        onTextEdited: Cfg.set("customChars", text)
    }
    Text {
        width: parent.width
        wrapMode: Text.Wrap
        color: Theme.scheme.fgSurfaceVariant
        font.pixelSize: Theme.bodySmall
        text: Cfg.s.charset === "braille" ? "Each cell is a 2 × 4 dot pattern, so it holds eight times the detail."
            : Cfg.s.charset === "blocks" ? "Five shades drawn as blocks."
            : Cfg.s.charset === "custom" ? "Type them in any order: they are sorted by how much ink each has in this font."
            : "The lightest character stands for the darkest parts."
    }
    GroupTitle { text: "Variation" }
    SettingSlider { key: "jitter"; label: "Character variation"; from: 0; to: 100 }
    ConnectedButtonGroup {
        segments: [{ value: "noise", label: "Noise" }, { value: "ordered", label: "Dither pattern" }]
        selected: Cfg.s.jitterMode
        h: 40
        opacity: Cfg.s.jitter > 0 ? 1 : 0.38
        onChanged: (v) => Cfg.set("jitterMode", v)
    }
    Text {
        width: parent.width
        wrapMode: Text.Wrap
        color: Theme.scheme.fgSurfaceVariant
        font.pixelSize: Theme.bodySmall
        text: "Lets neighbouring cells take lighter or heavier characters, so smooth areas get texture instead of bands."
    }
}
