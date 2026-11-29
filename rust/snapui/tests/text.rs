//! The interface's text in every script AnyCapture ships, rendered on the GPU (wgpu) as the window draws it, against the
//! image in tests/snapshots (Arabic and Urdu joined and right to left, Hindi and Bengali with their conjuncts, Chinese).
//! After an intended change: UPDATE_SNAPSHOTS=1 cargo test -p snapui, then look at the new image before committing.

use egui_kittest::Harness;

#[test]
fn scripts_render() {
    // Windows Server (the CI runner) may lack Nirmala UI, the font of the Indic scripts, and Microsoft YaHei
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    for font in ["Nirmala.ttc", "msyh.ttc"] {
        if !std::path::Path::new(&dir).join("Fonts").join(font).exists() {
            eprintln!("skipped: {font} is not installed");
            return;
        }
    }
    snapui::fixed_look_for_tests();
    let mut harness = Harness::builder().with_size(egui::vec2(760.0, 350.0)).build_ui(|ui| {
        snapui::install_fonts(ui.ctx());
        snapui::script_probe(ui);
    });
    harness.run();
    harness.snapshot("scripts");
}
