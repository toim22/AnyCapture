//! AnyCapture's user interface in egui (immediate mode: the UI is a function called every frame, which reads the state
//! and draws the widgets, instead of a tree of window objects kept in sync).
//!
//! - `host`: the windows (winit), drawn by egui on the GPU (wgpu), with their Win32 classes and messages
//! - the fonts and the text check of the scripts AnyCapture ships

use std::sync::{Arc, OnceLock};

use egui::{FontData, FontDefinitions, FontFamily};

pub mod droplist;
pub mod feedback;
pub mod form;
pub mod host;
pub mod icons;
pub mod menu;
pub mod caption;
pub mod qr;
pub mod theme;
pub mod widgets;
pub mod upload_ui;

static FIXED_LOOK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// For the snapshot tests: the same look on every machine (the light theme, Windows' default blue accent). Call it
/// before the first frame.
pub fn fixed_look_for_tests() {
    FIXED_LOOK.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn fixed_look() -> bool {
    FIXED_LOOK.load(std::sync::atomic::Ordering::Relaxed)
}

/// The interface font: Inter (SIL Open Font License, rust/resources/fonts), drawn for screens and the same on every
/// machine. Windows' own fonts follow it for the letters Inter lacks, so every language AnyCapture ships has its
/// letters: Segoe UI (Arabic, Hebrew), Nirmala UI (Hindi, Bengali and the other Indic scripts), Segoe UI Symbol,
/// Segoe UI Emoji and Microsoft YaHei UI (Chinese).
pub const INTER: &[u8] = include_bytes!("../../resources/fonts/Inter-Regular.ttf");
pub const INTER_MEDIUM: &[u8] = include_bytes!("../../resources/fonts/Inter-Medium.ttf");
pub const INTER_SEMIBOLD: &[u8] = include_bytes!("../../resources/fonts/Inter-SemiBold.ttf");

/// The egui family of the semibold face (headings, the wordmark).
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn install_fonts(ctx: &egui::Context) {
    static DEFS: OnceLock<FontDefinitions> = OnceLock::new();
    static ZH: OnceLock<FontDefinitions> = OnceLock::new();
    // The language is chosen when the program starts (another one takes a restart); only the layout tests switch it
    // within one process.
    let defs = if snapcore::i18n::current() == "zh" {
        ZH.get_or_init(|| load_fonts(true))
    } else {
        DEFS.get_or_init(|| load_fonts(false))
    };
    ctx.set_fonts(defs.clone());
}

/// The Chinese face: Microsoft YaHei UI, the second face of msyh.ttc (the first is Microsoft YaHei, with wider
/// spacing for documents). Every language has it, because the list of languages in Options names Chinese in Chinese
/// and the user's own text (file names, notes, captions) can be in Chinese whatever the interface's language. In the
/// Chinese interface it comes right after Inter, so the punctuation Inter lacks matches the Chinese letters instead of
/// coming from whichever Windows font happens to have it first.
const YAHEI: &str = "Microsoft YaHei UI";

/// Windows' fonts, opened once per process; every window's Context shares them.
fn system_fonts() -> &'static [(&'static str, Arc<FontData>)] {
    static FONTS: OnceLock<Vec<(&'static str, Arc<FontData>)>> = OnceLock::new();
    FONTS.get_or_init(|| {
        let dir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()) + r"\Fonts\";
        let mut fonts = Vec::new();
        for (name, file) in [
            ("Segoe UI", "segoeui.ttf"),
            ("Nirmala UI", "Nirmala.ttc"),
            ("Segoe UI Symbol", "seguisym.ttf"),
            ("Segoe UI Emoji", "seguiemj.ttf"),
            ("Consolas", "consola.ttf"),
        ] {
            let Ok(bytes) = std::fs::read(dir.clone() + file) else { continue };
            fonts.push((name, Arc::new(FontData::from_owned(bytes))));
        }
        if let Some(font) = map_font(&(dir + "msyh.ttc"), 1) {
            fonts.push((YAHEI, Arc::new(font)));
        }
        fonts
    })
}

/// A font file mapped into memory instead of read: msyh.ttc is 19 MB, and mapped it costs about 0.1 ms instead of
/// 7 ms and no memory of its own (only the pages of the letters drawn are read, and they stay in Windows' file cache).
fn map_font(path: &str, index: u32) -> Option<FontData> {
    let file = std::fs::File::open(path).ok()?;
    // SAFETY: the view stays valid while the process lives, even if the file is deleted (Windows refuses to truncate a
    // mapped file), and only installers write to the fonts folder.
    let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
    Some(FontData::from_blob(Arc::new(map), index))
}

/// The interface's families: Inter first, then Windows' fonts for the letters it lacks.
fn load_fonts(zh: bool) -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    for (name, bytes) in [("Inter", INTER), ("Inter Medium", INTER_MEDIUM), ("Inter SemiBold", INTER_SEMIBOLD)] {
        defs.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    let mut fallbacks = Vec::new();
    let mut mono = Vec::new();
    for (name, font) in system_fonts() {
        defs.font_data.insert((*name).to_owned(), font.clone());
        match *name {
            "Consolas" => mono.push(name.to_string()),
            YAHEI if zh => fallbacks.insert(0, name.to_string()),
            _ => fallbacks.push(name.to_string()),
        }
    }
    let body = std::iter::once(BODY_FACE.to_owned()).chain(fallbacks.iter().cloned());
    let prop = defs.families.entry(FontFamily::Proportional).or_default();
    prop.splice(0..0, body.clone());
    let monospace = defs.families.entry(FontFamily::Monospace).or_default();
    monospace.splice(0..0, mono.into_iter().chain(body));
    defs.families.insert(semibold(), std::iter::once("Inter SemiBold".to_owned()).chain(fallbacks).collect());
    defs
}

/// The face of the body text: Inter Medium reads better than Regular on screens without hinting (egui draws text
/// with grayscale antialiasing, like most GPU interfaces).
const BODY_FACE: &str = "Inter Medium";

/// The same font for the parts Windows draws (the owner-drawn menus): registered for this process only.
pub fn install_gdi_fonts() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| {
        for bytes in [INTER, INTER_MEDIUM, INTER_SEMIBOLD] {
            let mut n = 0u32;
            unsafe {
                windows::Win32::Graphics::Gdi::AddFontMemResourceEx(bytes.as_ptr() as _, bytes.len() as u32, None, &mut n);
            }
        }
    });
}

/// The GDI face name of the menus' font.
pub fn gdi_face() -> &'static str {
    "Inter"
}

/// Sample lines in the scripts Inter lacks: Arabic and Urdu (right to left, joined letters), Hindi and Bengali
/// (conjuncts and vowel signs) and Chinese.
pub const SCRIPT_SAMPLES: [(&str, &str); 6] = [
    ("pt", "Capturar a tela e salvar a imagem"),
    ("ar", "التقاط الشاشة وحفظ الصورة"),
    ("ur", "اسکرین کیپچر کریں"),
    ("hi", "स्क्रीन कैप्चर करें"),
    ("bn", "স্ক্রিন ক্যাপচার করুন"),
    ("zh", "截取屏幕并保存图像"),
];

pub fn script_probe(ui: &mut egui::Ui) {
    for (lang, text) in SCRIPT_SAMPLES {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(lang).monospace());
            ui.label(egui::RichText::new(text).size(44.0));
        });
    }
}
