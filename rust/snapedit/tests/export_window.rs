//! The Export window shows a card for each kind being exported (images, videos, or both), with that kind's options,
//! and fits the size it asks for. Snapshots in tests/snapshots; after an intended change:
//! UPDATE_SNAPSHOTS=1 cargo test -p snapedit --test export_window, then look at the new images before committing.

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use snapedit_app::export::{ExportForm, ExportOptions, WIDTH};

fn harness(images: usize, videos: usize, opt: ExportOptions) -> Harness<'static, ExportForm> {
    snapui::fixed_look_for_tests();
    let form = ExportForm::new(images, videos, opt, true);
    let size = egui::vec2(WIDTH + 40.0, form.height());
    let mut h = Harness::builder().with_size(size).build_ui_state(
        |ui, f: &mut ExportForm| {
            snapui::install_fonts(ui.ctx());
            snapui::theme::apply(ui.ctx());
            let _ = f.ui(ui);
        },
        form,
    );
    h.run_steps(2);
    // the window takes the height its content measured, as the app's window does
    let measured = h.state().height();
    h.set_size(egui::vec2(WIDTH + 40.0, measured));
    h.run_steps(2);
    h
}

/// The runner's software GPU draws a few antialiased pixels of the card icons differently from a graphics card
/// (2 to 4 in CI); a layout change moves far more pixels than this.
fn loose() -> egui_kittest::SnapshotOptions {
    egui_kittest::SnapshotOptions::new().max_failed_pixels(40)
}

/// The automation ids of the window's widgets.
fn aids(h: &Harness<'_, ExportForm>) -> Vec<String> {
    h.query_all_by(|n| n.author_id().is_some_and(|a| a.starts_with("AnyCaptureExport.")))
        .map(|n| n.accesskit_node().author_id().unwrap_or_default().to_owned())
        .collect()
}

/// Every widget lies inside the window, and the options above the strip with the buttons (the window's height comes
/// from its content).
fn assert_fits(h: &Harness<'_, ExportForm>) {
    let size = h.ctx.content_rect().size();
    for n in h.query_all_by(|n| n.bounding_box().is_some()) {
        let r = n.rect();
        let aid = n.accesskit_node().author_id().unwrap_or_default().to_owned();
        let button = aid == "AnyCaptureExport.Ok" || aid == "AnyCaptureExport.Cancel";
        let bottom = if button || r.top() < 0.5 { size.y } else { size.y - snapedit_app::export::BUTTONS_H };
        assert!(r.bottom() <= bottom + 0.5 && r.right() <= size.x + 0.5,
                "{:?} {:?} {aid} at {r:?} is outside the {size:?} window or under its buttons", n.accesskit_node().label(),
                n.accesskit_node().role());
    }
}

#[test]
fn images_only_show_the_image_options() {
    let opt = ExportOptions { image_format: 1, ..Default::default() };
    let mut h = harness(3, 0, opt);
    let a = aids(&h);
    assert!(a.contains(&"AnyCaptureExport.ImageFormat".into()) && a.contains(&"AnyCaptureExport.JpegQuality".into()), "{a:?}");
    assert!(!a.iter().any(|x| x.contains("Video") || x.contains("Gif")), "{a:?}");
    assert_fits(&h);
    h.snapshot_options("export_images", &loose());
}

#[test]
fn videos_only_show_the_video_options() {
    let opt = ExportOptions { video_gif: true, ..Default::default() };
    let mut h = harness(0, 2, opt);
    let a = aids(&h);
    assert!(a.contains(&"AnyCaptureExport.VideoFormat".into()) && a.contains(&"AnyCaptureExport.GifFps".into()), "{a:?}");
    assert!(!a.iter().any(|x| x.contains("Image") || x.contains("Jpeg")), "{a:?}");
    assert_fits(&h);
    h.snapshot_options("export_videos", &loose());
}

#[test]
fn a_mix_shows_both_cards() {
    let opt = ExportOptions { image_format: 5, webp_lossless: false, ..Default::default() };
    let mut h = harness(2, 1, opt);
    let a = aids(&h);
    for id in ["ImageFormat", "WebpLossless", "WebpQuality", "VideoFormat", "Zip", "Ok", "Cancel"] {
        assert!(a.contains(&format!("AnyCaptureExport.{id}")), "{id} missing: {a:?}");
    }
    assert!(!a.iter().any(|x| x.contains("Gif")), "MP4 has no GIF options: {a:?}");
    assert_fits(&h);
    h.snapshot_options("export_mixed", &loose());
}

#[test]
fn every_language_fits() {
    let lang = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lang");
    let fonts = std::path::Path::new(&std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts");
    for (code, _) in snapcore::i18n::LANGUAGES {
        let font = match code { "hi" | "bn" => Some("Nirmala.ttc"), "zh" => Some("msyh.ttc"), _ => None };
        if font.is_some_and(|f| !fonts.join(f).exists()) {
            continue;
        }
        snapcore::i18n::load(code, &lang);
        let opt = ExportOptions { image_format: 5, webp_lossless: false, video_gif: true, ..Default::default() };
        let h = harness(2, 1, opt);
        assert_fits(&h);
    }
    snapcore::i18n::load("pt", &lang);
}
