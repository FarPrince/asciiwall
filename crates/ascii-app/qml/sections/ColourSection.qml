import QtQuick
import AsciiWall

// The colours of the characters and of the background.
Column {
    spacing: 10
    readonly property string mode: Cfg.s.colourMode

    GroupTitle { text: "Characters"; topPadding: 0 }
    ChoiceChips {
        options: [
            { value: "source", label: "Image" }, { value: "boosted", label: "Image, boosted" },
            { value: "single", label: "One colour" }, { value: "gradient", label: "Gradient" }]
        selected: parent.mode
        onChanged: (v) => Cfg.set("colourMode", v)
    }
    SettingSlider { visible: parent.mode === "boosted"; key: "saturation"; label: "Saturation"; from: 0; to: 300 }
    SettingSlider { visible: parent.mode === "source" || parent.mode === "boosted"; key: "colourGain"; label: "Colour brightness"; from: 0; to: 400 }
    SettingSlider { visible: parent.mode === "source" || parent.mode === "boosted"; key: "colourLift"; label: "Brighten dark colours"; from: 0; to: 100 }
    SettingSlider { visible: parent.mode !== "single"; key: "colourJitter"; label: "Colour variation"; from: 0; to: 100 }
    ColourField { visible: parent.mode === "single" || parent.mode === "gradient"; key: "textColour"; label: parent.mode === "gradient" ? "From" : "Colour" }
    ColourField { visible: parent.mode === "gradient"; key: "gradientTo"; label: "To" }
    SettingSlider { visible: parent.mode === "gradient"; key: "gradientAngle"; label: "Angle"; from: 0; to: 360 }

    GroupTitle { text: "Background" }
    ColourField { key: "bgColour"; label: "Colour" }
}
