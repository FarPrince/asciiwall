import QtQuick
import AsciiWall

// The off-screen driver: opens the real window, walks through it and saves screenshots.
// (a debug build only: a release ignores APP_QML)
//   QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 APP_QML=tests/driver.qml \
//   XDG_CONFIG_HOME=<scratch> target/debug/asciiwall --out <dir> --image <file> [--export <file.png>]
// The steps call the same Engine functions the pointer handlers call. It ends with "driver: done" or "driver: FAILED".
QtObject {
    id: d
    readonly property var args: Qt.application.arguments
    function arg(k, def) { const i = args.indexOf(k); return i >= 0 && i + 1 < args.length ? args[i + 1] : def }
    readonly property string out: arg("--out", ".")
    property var win: Main {}
    property int failures: 0
    function check(ok, what) { if (!ok) { failures++; console.warn("driver: CHECK FAILED: " + what) } }
    function find(item, name) {
        if (!item) return null
        if (item.objectName === name) return item
        const kids = item.children || []
        for (let i = 0; i < kids.length; i++) { const r = find(kids[i], name); if (r) return r }
        return null
    }
    function shot(name, next) {
        win.contentItem.grabToImage(r => {
            console.warn((r.saveToFile(out + "/" + name + ".png") ? "driver: saved " : "driver: COULD NOT SAVE ") + name)
            next()
        })
    }
    readonly property var keys: ["image", "characters", "colour", "cutout", "effects", "output"]
    // each step: [what to do, milliseconds to wait before the next]
    property var steps: []
    property int at: 0
    function run() {
        if (at >= steps.length) {
            console.warn(failures === 0 ? "driver: done" : "driver: FAILED (" + failures + ")")
            Qt.exit(failures === 0 ? 0 : 1)
            return
        }
        const s = steps[at++]
        s[0](() => { timer.interval = s[1]; timer.restart() })
    }
    property Timer timer: Timer { onTriggered: d.run() }
    Component.onCompleted: {
        const S = []
        const act = (f, ms) => S.push([(next) => { f(); next() }, ms])
        const snap = (name) => S.push([(next) => d.shot(name, next), 50])
        act(() => {
            Engine.setPref("theme", '"light"')
            const img = d.arg("--image", "")
            if (img !== "") Engine.openImage(img)
        }, 1500)
        act(() => {
            d.check(Engine.hasImage, "the image opened")
            d.check(d.find(d.win.contentItem, "preview").frames > 0, "the preview got a frame")
        }, 50)
        for (const k of keys) { act(() => d.win.section = k, 700); snap("light-" + k) }
        // the controls' own paths: a setting, a preset, the brush, undo
        act(() => {
            d.win.section = "image"
            Engine.set("fontSize", "20"); Engine.set("charset", '"dense"')
        }, 600)
        act(() => { d.check(JSON.parse(Engine.cfg).fontSize === 20, "fontSize was set") ; Engine.applyPreset(1) }, 600)
        act(() => {
            d.check(JSON.parse(Engine.cfg).charset === "simple", "the preset was applied")
            const pv = d.find(d.win.contentItem, "preview")
            Engine.set("cutoutEnabled", "true")
            Engine.strokeBegin(pv.width * 0.2, pv.height * 0.2, pv.width, pv.height, false, 400)
            Engine.strokeTo(pv.width * 0.8, pv.height * 0.3, pv.width, pv.height)
            Engine.strokeEnd()
        }, 700)
        snap("brushed")
        act(() => { d.check(Engine.strokeCount === 1, "one stroke"); Engine.showView(1) }, 600)
        snap("mask-view")
        act(() => { Engine.undoStroke(); Engine.showView(0) }, 500)
        act(() => { d.check(Engine.strokeCount === 0, "undo removed the stroke"); Engine.setPref("theme", '"dark"') }, 600)
        for (const k of keys) { act(() => d.win.section = k, 700); snap("dark-" + k) }
        // the image-size multiplier in Output (the section is open from the loop above)
        act(() => {
            const f = d.find(d.win.contentItem, "sizeMultiplier")
            d.check(f !== null, "the multiplier field exists")
            if (f) { f.text = "1.5"; f.commit() }
        }, 600)
        act(() => {
            const c = JSON.parse(Engine.cfg), b = Engine.imageInfo.split(" × ")
            d.check(c.width === Math.round(b[0] * 1.5) && c.height === Math.round(b[1] * 1.5), "the multiplier set the size")
            d.check(d.find(d.win.contentItem, "sizeMultiplier").text === "1.5", "the multiplier field shows 1.5")
        }, 50)
        act(() => { const f = d.find(d.win.contentItem, "columnsField"); f.text = "300"; f.commit() }, 600)
        act(() => d.check(Engine.gridInfo.startsWith("300 "), "300 characters across: " + Engine.gridInfo), 50)
        snap("dark-multiplier")
        act(() => { Engine.set("width", "1920"); Engine.set("height", "1080") }, 300)
        const exp = d.arg("--export", "")
        if (exp !== "") {
            act(() => { Engine.set("cutoutEnabled", "false"); Engine.exportPng(exp) }, 2500)
            act(() => d.check(Engine.lastExport !== "" && !Engine.exporting, "the export finished"), 50)
        }
        steps = S
        timer.interval = 800
        timer.start()
    }
}
