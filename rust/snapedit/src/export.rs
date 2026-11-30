//! Export (Recent captures and the Library, right-click › Export…): a window of its own in the programs' theme, with a
//! card for the images and one for the videos, each only when the chosen items have that kind, then Export as ZIP. The
//! options are kept in the registry for the next export. The program opens the window, draws it with `ExportForm::ui`
//! and does the export when `ui` says so (app/docs.rs).

use egui::{CornerRadius, RichText, Stroke, vec2};
use snapui::theme;
use snapui::widgets;

use crate::panels::tag;
use crate::tr;

/// The image formats, in the order of the list (ExportFormat keeps the index; the first five are the ones it had).
pub const IMAGE_FORMATS: [(&str, &str); 7] =
    [("PNG", ".png"), ("JPEG", ".jpg"), ("BMP", ".bmp"), ("GIF", ".gif"), ("TIFF", ".tif"), ("WebP", ".webp"), ("AVIF", ".avif")];
const JPEG: usize = 1;
const WEBP: usize = 5;
const AVIF: usize = 6;

/// What an export writes.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportOptions {
    /// an index into IMAGE_FORMATS
    pub image_format: usize,
    pub jpeg_quality: i32,
    pub webp_lossless: bool,
    pub webp_quality: i32,
    pub avif_quality: i32,
    /// the videos as animated GIFs instead of their MP4 files
    pub video_gif: bool,
    pub gif_fps: i32,
    /// a wider video is scaled down to this width; a narrower one keeps its own
    pub gif_width: i32,
    pub gif_16_colors: bool,
    pub gif_dither: bool,
    pub gif_delta: bool,
    pub zip: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        ExportOptions {
            image_format: 0,
            jpeg_quality: 90,
            webp_lossless: true,
            webp_quality: 90,
            avif_quality: 80,
            video_gif: false,
            gif_fps: 10,
            gif_width: 640,
            gif_16_colors: false,
            gif_dither: true,
            gif_delta: true,
            zip: false,
        }
    }
}

fn reg_dw(name: &str, def: u32) -> u32 {
    snapcore::reg::get_dword(name.as_ref(), def, Some("Editor".as_ref()))
}

fn set_reg_dw(name: &str, v: u32) {
    snapcore::reg::set_dword(name.as_ref(), v, Some("Editor".as_ref()));
}

/// WebP and AVIF keep their settings at the root, shared with Save as (codec::SaveOptions::from_settings).
fn reg_root(name: &str, def: u32) -> u32 {
    snapcore::reg::get_dword(name.as_ref(), def, None)
}

fn set_reg_root(name: &str, v: u32) {
    snapcore::reg::set_dword(name.as_ref(), v, None);
}

impl ExportOptions {
    /// The options of the last export.
    pub fn load() -> Self {
        let d = ExportOptions::default();
        ExportOptions {
            image_format: (reg_dw("ExportFormat", 0) as usize).min(IMAGE_FORMATS.len() - 1),
            jpeg_quality: reg_dw("ExportJpegQuality", d.jpeg_quality as u32).clamp(1, 100) as i32,
            webp_lossless: reg_root("WebPLossless", 1) != 0,
            webp_quality: reg_root("WebPQuality", d.webp_quality as u32).clamp(1, 100) as i32,
            avif_quality: reg_root("AvifQuality", d.avif_quality as u32).clamp(1, 100) as i32,
            video_gif: reg_dw("ExportVideoGif", 0) != 0,
            gif_fps: reg_dw("ExportGifFps", d.gif_fps as u32).clamp(1, 30) as i32,
            gif_width: reg_dw("ExportGifWidth", d.gif_width as u32).clamp(32, 3840) as i32,
            gif_16_colors: reg_dw("ExportGif16Colors", 0) != 0,
            gif_dither: reg_dw("ExportGifDither", 1) != 0,
            gif_delta: reg_dw("ExportGifDelta", 1) != 0,
            zip: reg_dw("ExportZip", 0) != 0,
        }
    }

    pub fn save(&self) {
        set_reg_dw("ExportFormat", self.image_format as u32);
        set_reg_dw("ExportJpegQuality", self.jpeg_quality as u32);
        set_reg_root("WebPLossless", self.webp_lossless as u32);
        set_reg_root("WebPQuality", self.webp_quality as u32);
        set_reg_root("AvifQuality", self.avif_quality as u32);
        set_reg_dw("ExportVideoGif", self.video_gif as u32);
        set_reg_dw("ExportGifFps", self.gif_fps as u32);
        set_reg_dw("ExportGifWidth", self.gif_width as u32);
        set_reg_dw("ExportGif16Colors", self.gif_16_colors as u32);
        set_reg_dw("ExportGifDither", self.gif_dither as u32);
        set_reg_dw("ExportGifDelta", self.gif_delta as u32);
        set_reg_dw("ExportZip", self.zip as u32);
    }

    /// The extension of the exported images.
    pub fn image_ext(&self) -> &'static str {
        IMAGE_FORMATS[self.image_format].1
    }
}

/// What the window's buttons asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportAnswer {
    Export,
    Cancel,
}

/// The window's state: how many images and videos are being exported, and the options.
pub struct ExportForm {
    pub images: usize,
    pub videos: usize,
    pub opt: ExportOptions,
    /// AVIF can be written on this machine (Windows' AV1 encoder): else it is not in the list
    avif: bool,
    /// the height the content took in the last frame (0 before the first)
    content_h: f32,
}

/// Width of the window's content and of a card's control column.
pub const WIDTH: f32 = 480.0;
const CONTROL_W: f32 = 220.0;
const CARD_PAD: f32 = 14.0;
const MARGIN: f32 = 20.0;
/// Height of the strip with the buttons at the bottom.
pub const BUTTONS_H: f32 = 60.0;

impl ExportForm {
    pub fn new(images: usize, videos: usize, opt: ExportOptions, avif: bool) -> ExportForm {
        let mut opt = opt;
        if !avif && opt.image_format == AVIF {
            opt.image_format = 0;
        }
        ExportForm { images, videos, opt, avif, content_h: 0.0 }
    }

    /// The window's title.
    pub fn title(&self) -> String {
        crate::tr("Exportar %zu item(ns)").replace("%zu", &(self.images + self.videos).to_string())
    }

    /// The window's height for its content, in points: what the last frame measured, or an estimate before the first.
    pub fn height(&self) -> f32 {
        if self.content_h > 0.0 {
            return (self.content_h + BUTTONS_H).ceil();
        }
        let card = |rows: usize| 2.0 * CARD_PAD + 28.0 + rows as f32 * 40.0;
        let mut h = 40.0 + 36.0 + BUTTONS_H;
        if self.images > 0 {
            h += card(1 + self.image_rows()) + 12.0;
        }
        if self.videos > 0 {
            h += card(if self.opt.video_gif { 6 } else { 1 }) + 12.0;
        }
        h
    }

    /// The rows of the image card under the format: the format's own options.
    fn image_rows(&self) -> usize {
        match self.opt.image_format {
            JPEG | AVIF => 1,
            WEBP => if self.opt.webp_lossless { 1 } else { 2 },
            _ => 0,
        }
    }

    /// Draws a frame; Some when a button (or Esc, or Enter) answered.
    pub fn ui(&mut self, ui: &mut egui::Ui) -> Option<ExportAnswer> {
        let t = theme::tokens();
        let mut answer = None;
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            answer = Some(ExportAnswer::Cancel);
        }
        egui::Panel::bottom("buttons").exact_size(BUTTONS_H).resizable(false).show_separator_line(false)
            .frame(egui::Frame::new().fill(t.card).inner_margin(egui::Margin::symmetric(20, 0)))
            .show(ui, |ui| {
                ui.painter().hline(ui.max_rect().x_range(), ui.max_rect().top(), Stroke::new(1.0, t.card_border));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let r = widgets::primary_button(ui, &tr("Exportar"), true);
                    tag(ui, &r, "AnyCaptureExport.Ok");
                    if r.clicked() {
                        answer = Some(ExportAnswer::Export);
                    }
                    let r = widgets::secondary_button(ui, &tr("Cancelar"), true);
                    tag(ui, &r, "AnyCaptureExport.Cancel");
                    if r.clicked() {
                        answer = Some(ExportAnswer::Cancel);
                    }
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(t.window).inner_margin(egui::Margin::same(MARGIN as i8))).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let top = ui.cursor().top();
            if self.images > 0 {
                card(ui, &tr("Imagens"), self.images, snapui::icons::Icon::Image, |ui| self.images_ui(ui));
                ui.add_space(4.0);
            }
            if self.videos > 0 {
                card(ui, &tr("Vídeos"), self.videos, snapui::icons::Icon::Video, |ui| self.videos_ui(ui));
                ui.add_space(4.0);
            }
            let r = widgets::toggle(ui, &mut self.opt.zip, &tr("Exportar como ZIP (todos juntos em um arquivo)"), ui.available_width());
            tag(ui, &r, "AnyCaptureExport.Zip");
            self.content_h = r.rect.bottom() - top + 2.0 * MARGIN + 6.0;
        });
        answer
    }

    fn images_ui(&mut self, ui: &mut egui::Ui) {
        let names: Vec<String> = IMAGE_FORMATS.iter().take(if self.avif { 7 } else { 6 }).map(|f| f.0.to_owned()).collect();
        row(ui, &tr("Formato"), |ui, l| {
            let r = widgets::combo_index(ui, "image-format", &mut self.opt.image_format, &names, CONTROL_W).labelled_by(l);
            tag(ui, &r, "AnyCaptureExport.ImageFormat");
        });
        match self.opt.image_format {
            JPEG => slider(ui, &tr("Qualidade JPEG (1–100)"), &mut self.opt.jpeg_quality, 1..=100, "AnyCaptureExport.JpegQuality"),
            WEBP => {
                let r = widgets::toggle(ui, &mut self.opt.webp_lossless, &tr("Sem perdas (ideal para capturas de tela)"), ui.available_width());
                tag(ui, &r, "AnyCaptureExport.WebpLossless");
                if !self.opt.webp_lossless {
                    slider(ui, &tr("Qualidade com perdas (1–100)"), &mut self.opt.webp_quality, 1..=100, "AnyCaptureExport.WebpQuality");
                }
            }
            AVIF => slider(ui, &tr("Qualidade AVIF (1–100)"), &mut self.opt.avif_quality, 1..=100, "AnyCaptureExport.AvifQuality"),
            _ => {}
        }
    }

    fn videos_ui(&mut self, ui: &mut egui::Ui) {
        let names = [tr("MP4 (como gravado)"), tr("GIF animado")];
        let mut sel = self.opt.video_gif as usize;
        row(ui, &tr("Formato"), |ui, l| {
            let r = widgets::combo_index(ui, "video-format", &mut sel, &names, CONTROL_W).labelled_by(l);
            tag(ui, &r, "AnyCaptureExport.VideoFormat");
        });
        self.opt.video_gif = sel == 1;
        if !self.opt.video_gif {
            return;
        }
        slider(ui, &tr("Quadros por segundo"), &mut self.opt.gif_fps, 1..=30, "AnyCaptureExport.GifFps");
        slider(ui, &tr("Largura máxima (px)"), &mut self.opt.gif_width, 32..=1920, "AnyCaptureExport.GifWidth");
        let colors = [tr("256 cores"), tr("16 cores (arquivo menor)")];
        let mut c = self.opt.gif_16_colors as usize;
        row(ui, &tr("Cores"), |ui, l| {
            let r = widgets::combo_index(ui, "gif-colors", &mut c, &colors, CONTROL_W).labelled_by(l);
            tag(ui, &r, "AnyCaptureExport.GifColors");
        });
        self.opt.gif_16_colors = c == 1;
        let w = ui.available_width();
        let r = widgets::toggle(ui, &mut self.opt.gif_dither, &tr("Pontilhado (dithering)"), w);
        tag(ui, &r, "AnyCaptureExport.GifDither");
        let r = widgets::toggle(ui, &mut self.opt.gif_delta, &tr("Quadros delta (só o que mudou)"), w);
        tag(ui, &r, "AnyCaptureExport.GifDelta");
    }
}

/// A card: the kind's icon, its name and how many there are, then its options.
fn card(ui: &mut egui::Ui, title: &str, count: usize, icon: snapui::icons::Icon, body: impl FnOnce(&mut egui::Ui)) {
    let t = theme::tokens();
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.card_border))
        .corner_radius(CornerRadius::same(t.radius_lg))
        .inner_margin(egui::Margin::same(CARD_PAD as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), egui::Sense::hover());
                snapui::icons::draw(ui.painter(), icon, r, t.accent);
                ui.label(RichText::new(title).family(snapui::semibold()).size(t.body + 1.0).color(t.text));
                let n = RichText::new(count.to_string()).size(t.body - 1.0).color(t.text_dim);
                ui.add(egui::Label::new(n).selectable(false));
            });
            body(ui);
        });
}

/// A row with the label on the left and its control at the right edge; the control gets the label's id, so screen
/// readers (and UI Automation) name it after the label.
fn row(ui: &mut egui::Ui, label: &str, control: impl FnOnce(&mut egui::Ui, egui::Id)) {
    let t = theme::tokens();
    ui.horizontal(|ui| {
        let w = (ui.available_width() - CONTROL_W - 8.0).max(60.0);
        let l = ui.allocate_ui_with_layout(vec2(w, widgets::ROW_H), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_width(w);
            ui.add(egui::Label::new(RichText::new(label).color(t.text)).truncate())
        }).inner;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| control(ui, l.id));
    });
}

/// A slider row: the label, then the slider and its value box in the control column.
fn slider(ui: &mut egui::Ui, label: &str, v: &mut i32, range: std::ops::RangeInclusive<i32>, aid: &str) {
    row(ui, label, |ui, l| {
        let n = ui.add_sized([52.0, 28.0], egui::DragValue::new(v).range(range.clone())).labelled_by(l);
        tag(ui, &n, &format!("{aid}.Value"));
        ui.spacing_mut().slider_width = CONTROL_W - 60.0;
        let r = ui.add(egui::Slider::new(v, range).show_value(false)).labelled_by(l);
        tag(ui, &r, aid);
    });
}

/// The look of the window's background, for its WindowSpec.
pub fn clear_color() -> [f32; 4] {
    let [r, g, b, _] = theme::tokens().window.to_normalized_gamma_f32();
    [r, g, b, 1.0]
}
