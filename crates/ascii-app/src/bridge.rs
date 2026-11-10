// QML's view of the app: the Engine singleton (properties and calls) and the PreviewItem that shows rendered frames.
// The app itself lives in a thread-local [App] on the UI thread, borrowed only for as long as one call takes and
// never while a property is set (setting one runs QML bindings, which may call back in).
use crate::app::{App, FrameSink, Job, Post};
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QImage, QImageFormat, QRect, QString, QStringList};
use std::cell::RefCell;
use std::sync::{Arc, Mutex, OnceLock};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
        include!("cxx-qt-lib/qsizef.h");
        type QSizeF = cxx_qt_lib::QSizeF;
        include!("cxx-qt-lib/qpainter.h");
        type QPainter = cxx_qt_lib::QPainter;
        include!(<QtQuick/QQuickPaintedItem>);
        type QQuickPaintedItem;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(QString, cfg)]
        #[qproperty(QString, defaults)]
        #[qproperty(QString, prefs)]
        #[qproperty(QString, scheme)]
        #[qproperty(bool, dark)]
        #[qproperty(bool, reduced_motion)]
        #[qproperty(bool, window_active)]
        #[qproperty(bool, has_image)]
        #[qproperty(QString, image_name)]
        #[qproperty(QString, image_info)]
        #[qproperty(QString, grid_info)]
        #[qproperty(bool, busy)]
        #[qproperty(bool, exporting)]
        #[qproperty(QString, last_export)]
        #[qproperty(QStringList, fonts)]
        #[qproperty(QString, font_name)]
        #[qproperty(QString, presets)]
        #[qproperty(QString, sizes)]
        #[qproperty(i32, toast_rev)]
        #[qproperty(QString, toast_text)]
        #[qproperty(bool, model_ready)]
        #[qproperty(bool, cutout_busy)]
        #[qproperty(bool, has_matte)]
        #[qproperty(i32, stroke_count)]
        #[qproperty(bool, downloading)]
        #[qproperty(f64, download_progress)]
        #[qproperty(QString, runtime_error)]
        #[qproperty(QString, gfonts)]
        #[qproperty(i32, view)]
        type Engine = super::EngineRust;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qinvokable]
        fn init(self: Pin<&mut Engine>);
        #[qinvokable]
        fn flush(self: Pin<&mut Engine>);
        #[qinvokable]
        fn set(self: Pin<&mut Engine>, key: &QString, value: &QString);
        #[qinvokable]
        fn reset(self: Pin<&mut Engine>, key: &QString);
        #[qinvokable]
        fn set_columns(self: Pin<&mut Engine>, cols: i32);
        #[qinvokable]
        fn set_pref(self: Pin<&mut Engine>, key: &QString, value: &QString);
        #[qinvokable]
        fn set_system_dark(self: Pin<&mut Engine>, on: bool);
        #[qinvokable]
        fn set_active(self: Pin<&mut Engine>, on: bool);

        #[qinvokable]
        fn open_image(self: Pin<&mut Engine>, path: &QString);
        #[qinvokable]
        fn close_image(self: Pin<&mut Engine>);
        #[qinvokable]
        fn open_background(self: Pin<&mut Engine>, path: &QString);
        #[qinvokable]
        fn set_preview_size(self: Pin<&mut Engine>, w: i32, h: i32);
        #[qinvokable]
        fn show_view(self: Pin<&mut Engine>, v: i32);

        #[qinvokable]
        fn export_png(self: Pin<&mut Engine>, path: &QString);
        #[qinvokable]
        fn export_text(self: Pin<&mut Engine>, path: &QString);
        #[qinvokable]
        fn text(self: &Engine) -> QString;
        #[qinvokable]
        fn default_export_name(self: &Engine, ext: &QString) -> QString;
        #[qinvokable]
        fn local_path(self: &Engine, url: &QString) -> QString;

        #[qinvokable]
        fn apply_preset(self: Pin<&mut Engine>, i: i32);
        #[qinvokable]
        fn save_preset(self: Pin<&mut Engine>, name: &QString);
        #[qinvokable]
        fn delete_preset(self: Pin<&mut Engine>, i: i32);
        #[qinvokable]
        fn restore_presets(self: Pin<&mut Engine>);
        #[qinvokable]
        fn apply_size(self: Pin<&mut Engine>, i: i32);
        #[qinvokable]
        fn save_size(self: Pin<&mut Engine>, name: &QString);
        #[qinvokable]
        fn delete_size(self: Pin<&mut Engine>, i: i32);
        #[qinvokable]
        fn restore_sizes(self: Pin<&mut Engine>);

        #[qinvokable]
        fn download_model(self: Pin<&mut Engine>);
        #[qinvokable]
        fn cancel_download(self: Pin<&mut Engine>);
        #[qinvokable]
        fn run_cutout(self: Pin<&mut Engine>);
        #[qinvokable]
        fn clear_matte(self: Pin<&mut Engine>);
        #[qinvokable]
        fn stroke_begin(self: Pin<&mut Engine>, x: f64, y: f64, item_w: f64, item_h: f64, keep: bool, size: f64);
        #[qinvokable]
        fn stroke_to(self: Pin<&mut Engine>, x: f64, y: f64, item_w: f64, item_h: f64);
        #[qinvokable]
        fn stroke_end(self: Pin<&mut Engine>);
        #[qinvokable]
        fn undo_stroke(self: Pin<&mut Engine>);
        #[qinvokable]
        fn clear_strokes(self: Pin<&mut Engine>);

        #[qinvokable]
        fn add_font_file(self: Pin<&mut Engine>, path: &QString);
        #[qinvokable]
        fn download_font(self: Pin<&mut Engine>, family: &QString);
    }
    impl cxx_qt::Threading for Engine {}
    impl cxx_qt::Initialize for Engine {}

    #[auto_cxx_name]
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QQuickPaintedItem]
        #[qproperty(i32, frames)]
        type PreviewItem = super::PreviewItemRust;

        #[qinvokable]
        #[cxx_override]
        unsafe fn paint(self: Pin<&mut PreviewItem>, painter: *mut QPainter);
        #[inherit]
        fn size(self: &PreviewItem) -> QSizeF;
        #[inherit]
        fn update(self: Pin<&mut PreviewItem>);
    }
    impl cxx_qt::Threading for PreviewItem {}
    impl cxx_qt::Initialize for PreviewItem {}
}

#[derive(Default)]
pub struct EngineRust {
    cfg: QString,
    defaults: QString,
    prefs: QString,
    scheme: QString,
    dark: bool,
    reduced_motion: bool,
    window_active: bool,
    has_image: bool,
    image_name: QString,
    image_info: QString,
    grid_info: QString,
    busy: bool,
    exporting: bool,
    last_export: QString,
    fonts: QStringList,
    font_name: QString,
    presets: QString,
    sizes: QString,
    toast_rev: i32,
    toast_text: QString,
    model_ready: bool,
    cutout_busy: bool,
    has_matte: bool,
    stroke_count: i32,
    downloading: bool,
    download_progress: f64,
    runtime_error: QString,
    gfonts: QString,
    view: i32,
}

#[derive(Default)]
pub struct PreviewItemRust {
    /// Counts the frames shown (the test driver waits on it).
    frames: i32,
    image: Option<QImage>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}
static UI: OnceLock<cxx_qt::CxxQtThread<qobject::Engine>> = OnceLock::new();
/// The preview item on screen (there is one), for the render thread to hand frames to.
static PREVIEW: Mutex<Option<cxx_qt::CxxQtThread<qobject::PreviewItem>>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.borrow_mut().as_mut().map(f))
}

fn qs(s: &str) -> QString {
    QString::from(s)
}

fn qsl(v: &[String]) -> QStringList {
    let mut l = QStringList::default();
    for s in v {
        l.append(QString::from(s.as_str()));
    }
    l
}

fn json(s: &QString) -> serde_json::Value {
    serde_json::from_str(&s.to_string()).unwrap_or(serde_json::Value::Null)
}

/// The app starts with the Engine, so every binding finds its values from the first evaluation on.
impl cxx_qt::Initialize for qobject::Engine {
    fn initialize(self: Pin<&mut Self>) {
        self.init();
    }
}

impl cxx_qt::Initialize for qobject::PreviewItem {
    fn initialize(self: Pin<&mut Self>) {
        *PREVIEW.lock().unwrap() = Some(self.qt_thread());
    }
}

impl qobject::PreviewItem {
    /// Draws the newest frame over the whole item. The frame was rendered at the item's size in device pixels.
    ///
    /// # Safety
    /// `painter` is Qt's, valid for this call.
    pub unsafe fn paint(self: Pin<&mut Self>, painter: *mut qobject::QPainter) {
        let Some(painter) = painter.as_mut() else { return };
        let painter = Pin::new_unchecked(painter);
        let size = self.as_ref().size();
        if let Some(img) = &self.rust().image {
            // Qt has scaled the painter by the display's scale factor. Stretching the painter's window by the same
            // factor cancels it, so the frame's pixels land on the screen's pixels one for one (no blur at 125 % or 150 %).
            let mut painter = painter;
            let v = painter.viewport();
            if size.width() > 0.0 && size.height() > 0.0 {
                let ww = (v.width() as f64 * v.width() as f64 / size.width()).round() as i32;
                let wh = (v.height() as f64 * v.height() as f64 / size.height()).round() as i32;
                painter.as_mut().set_window(&QRect::new(0, 0, ww.max(1), wh.max(1)));
            }
            painter.draw_image(&QRect::new(0, 0, v.width(), v.height()), img);
        }
    }
}

impl qobject::Engine {
    /// Copies the app's state into the properties QML binds to. A setter only signals when the value changed.
    fn sync(mut self: Pin<&mut Self>) {
        let Some(s) = with(|a| a.snapshot()) else { return };
        self.as_mut().set_cfg(qs(&s.cfg));
        self.as_mut().set_prefs(qs(&s.ui));
        self.as_mut().set_scheme(qs(&s.scheme));
        self.as_mut().set_dark(s.dark);
        self.as_mut().set_reduced_motion(s.reduced_motion);
        self.as_mut().set_window_active(s.window_active);
        self.as_mut().set_has_image(s.has_image);
        self.as_mut().set_image_name(qs(&s.image_name));
        self.as_mut().set_image_info(qs(&s.image_info));
        self.as_mut().set_grid_info(qs(&s.grid_info));
        self.as_mut().set_busy(s.busy);
        self.as_mut().set_exporting(s.exporting);
        self.as_mut().set_last_export(qs(&s.last_export));
        self.as_mut().set_fonts(qsl(&s.fonts));
        self.as_mut().set_font_name(qs(&s.font_name));
        self.as_mut().set_presets(qs(&s.presets));
        self.as_mut().set_sizes(qs(&s.sizes));
        self.as_mut().set_toast_text(qs(&s.toast_text));
        self.as_mut().set_toast_rev(s.toast_rev);
        self.as_mut().set_model_ready(s.model_ready);
        self.as_mut().set_cutout_busy(s.cutout_busy);
        self.as_mut().set_has_matte(s.has_matte);
        self.as_mut().set_stroke_count(s.stroke_count);
        self.as_mut().set_downloading(s.downloading);
        self.as_mut().set_download_progress(s.download_progress);
        self.as_mut().set_runtime_error(qs(&s.runtime_error));
        self.as_mut().set_gfonts(qs(&s.gfonts));
        self.as_mut().set_view(s.view);
    }

    fn call(mut self: Pin<&mut Self>, f: impl FnOnce(&mut App)) {
        with(f);
        self.as_mut().sync();
    }

    pub fn init(mut self: Pin<&mut Self>) {
        if APP.with(|a| a.borrow().is_some()) {
            return;
        }
        let _ = UI.set(self.qt_thread());
        let post: Post = Arc::new(|job: Job| {
            if let Some(ui) = UI.get() {
                let _ = ui.queue(move |e| e.call(job));
            }
        });
        let sink: FrameSink = Arc::new(|frame| {
            if let Some(t) = PREVIEW.lock().unwrap().as_ref() {
                let _ = t.queue(move |mut item| {
                    let (w, h) = (frame.w as i32, frame.h as i32);
                    // Safety: the renderer's buffer is w x h RGBA bytes, opaque
                    let img = unsafe { QImage::from_raw_bytes(frame.rgba, w, h, QImageFormat::Format_RGBX8888) };
                    item.as_mut().rust_mut().image = Some(img);
                    let n = *item.frames() + 1;
                    item.as_mut().set_frames(n);
                    item.update();
                });
            }
        });
        let app = App::new(post, sink);
        APP.with(|a| *a.borrow_mut() = Some(app));
        self.as_mut().set_defaults(qs(&ascii_core::Settings::default().to_json()));
        self.sync();
    }

    pub fn flush(self: Pin<&mut Self>) {
        with(|a| a.save());
    }
    pub fn set(self: Pin<&mut Self>, key: &QString, value: &QString) {
        let (k, v) = (key.to_string(), json(value));
        self.call(|a| a.set(&k, v));
    }
    pub fn set_columns(self: Pin<&mut Self>, cols: i32) {
        self.call(|a| a.set_columns(cols.max(1) as u32));
    }
    pub fn reset(self: Pin<&mut Self>, key: &QString) {
        let k = key.to_string();
        self.call(|a| a.reset(&k));
    }
    pub fn set_pref(self: Pin<&mut Self>, key: &QString, value: &QString) {
        let (k, v) = (key.to_string(), json(value));
        self.call(|a| a.set_ui(&k, v));
    }
    pub fn set_system_dark(self: Pin<&mut Self>, on: bool) {
        self.call(|a| a.system_dark = on);
    }
    pub fn set_active(self: Pin<&mut Self>, on: bool) {
        self.call(|a| a.window_active = on);
    }

    pub fn open_image(self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        self.call(|a| a.open_image(&p));
    }
    pub fn close_image(self: Pin<&mut Self>) {
        self.call(|a| a.close_image());
    }
    pub fn open_background(self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        self.call(|a| a.open_background(&p));
    }
    pub fn set_preview_size(self: Pin<&mut Self>, w: i32, h: i32) {
        self.call(|a| a.set_preview_size(w.max(0) as u32, h.max(0) as u32));
    }
    pub fn show_view(self: Pin<&mut Self>, v: i32) {
        self.call(|a| a.set_view(v));
    }

    pub fn export_png(self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        self.call(|a| a.export_png(&p));
    }
    pub fn export_text(self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        self.call(|a| a.export_text(&p));
    }
    pub fn text(&self) -> QString {
        qs(&with(|a| a.text()).unwrap_or_default())
    }
    pub fn default_export_name(&self, ext: &QString) -> QString {
        qs(&with(|a| a.default_export_name(&ext.to_string())).unwrap_or_default())
    }
    pub fn local_path(&self, url: &QString) -> QString {
        qs(&crate::app::local_path(&url.to_string()))
    }

    pub fn apply_preset(self: Pin<&mut Self>, i: i32) {
        self.call(|a| a.apply_preset(i.max(0) as usize));
    }
    pub fn save_preset(self: Pin<&mut Self>, name: &QString) {
        let n = name.to_string();
        self.call(|a| a.save_preset(&n));
    }
    pub fn delete_preset(self: Pin<&mut Self>, i: i32) {
        self.call(|a| a.delete_preset(i.max(0) as usize));
    }
    pub fn restore_presets(self: Pin<&mut Self>) {
        self.call(|a| a.restore_presets());
    }
    pub fn apply_size(self: Pin<&mut Self>, i: i32) {
        self.call(|a| a.apply_size(i.max(0) as usize));
    }
    pub fn save_size(self: Pin<&mut Self>, name: &QString) {
        let n = name.to_string();
        self.call(|a| a.save_size(&n));
    }
    pub fn delete_size(self: Pin<&mut Self>, i: i32) {
        self.call(|a| a.delete_size(i.max(0) as usize));
    }
    pub fn restore_sizes(self: Pin<&mut Self>) {
        self.call(|a| a.restore_sizes());
    }

    pub fn download_model(self: Pin<&mut Self>) {
        self.call(|a| a.download_model());
    }
    pub fn cancel_download(self: Pin<&mut Self>) {
        self.call(|a| a.cancel_download());
    }
    pub fn run_cutout(self: Pin<&mut Self>) {
        self.call(|a| a.run_cutout());
    }
    pub fn clear_matte(self: Pin<&mut Self>) {
        self.call(|a| a.clear_matte());
    }
    pub fn stroke_begin(self: Pin<&mut Self>, x: f64, y: f64, item_w: f64, item_h: f64, keep: bool, size: f64) {
        self.call(|a| a.stroke_begin(x, y, item_w, item_h, keep, size));
    }
    pub fn stroke_to(self: Pin<&mut Self>, x: f64, y: f64, item_w: f64, item_h: f64) {
        self.call(|a| a.stroke_to(x, y, item_w, item_h));
    }
    pub fn stroke_end(self: Pin<&mut Self>) {
        self.call(|a| a.stroke_end());
    }
    pub fn undo_stroke(self: Pin<&mut Self>) {
        self.call(|a| a.undo_stroke());
    }
    pub fn clear_strokes(self: Pin<&mut Self>) {
        self.call(|a| a.clear_strokes());
    }

    pub fn add_font_file(self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        self.call(|a| a.add_font_file(&p));
    }
    pub fn download_font(self: Pin<&mut Self>, family: &QString) {
        let f = family.to_string();
        self.call(|a| a.download_font(&f));
    }
}
