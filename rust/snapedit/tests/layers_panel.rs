//! The Layers tab stays under the right panel's tabs: it once laid itself out from the panel's top edge, so its
//! "Layers" heading was drawn over the "Properties" tab.

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use snapcore::gdip::pt;
use snapcore::image::Image;
use snapedit_app::canvas::{Canvas, Mods, Tool};
use snapedit_app::doc::Document;

struct State {
    cv: Canvas,
    tabs: Vec<egui::Rect>,
}

/// A document with an arrow and a rectangle on it.
fn canvas() -> Canvas {
    let mut c = Canvas::default();
    (c.view_w, c.view_h) = (700, 700);
    c.docs.push(Document::from_image(Image::new(800, 600, 0xFFFFFFFF), "t"));
    c.set_document(Some(0));
    for (tool, a, b) in [(Tool::Arrow, (100.0, 100.0), (300.0, 250.0)), (Tool::Shape, (350.0, 120.0), (500.0, 300.0))] {
        c.set_tool(tool);
        let (a, b) = (c.to_screen(pt(a.0, a.1)), c.to_screen(pt(b.0, b.1)));
        c.on_down(a, false, Mods::default());
        c.on_move(((a.0 + b.0) / 2, (a.1 + b.1) / 2), Mods::default());
        c.on_move(b, Mods::default());
        c.on_up(b, Mods::default());
    }
    c
}

#[test]
fn layers_stay_under_the_tabs() {
    snapui::fixed_look_for_tests();
    let state = State { cv: canvas(), tabs: Vec::new() };
    let mut h = Harness::builder().with_size(egui::vec2(1000.0, 700.0)).with_accessibility_check(false).build_ui_state(
        |ui, s: &mut State| {
            snapui::install_fonts(ui.ctx());
            snapui::theme::apply(ui.ctx());
            // the right panel as in the app (app/mod.rs): the tabs, a separator, then the Layers tab
            snapedit_app::panels::right_panel(ui.ctx()).show(ui, |ui| {
                s.tabs = ui.horizontal(|ui| {
                    ["Propriedades", "Efeitos", "Camadas"].iter().enumerate()
                        .map(|(i, name)| ui.selectable_label(i == 2, snapcore::i18n::tr_str(name)).rect).collect()
                }).inner;
                ui.separator();
                let _ = snapedit_app::panels::layers(ui, &s.cv);
            });
            egui::CentralPanel::default().show(ui, |_| {});
        },
        state,
    );
    h.run_steps(3);
    let tabs = h.state().tabs.clone();
    let (tabs_top, tabs_bottom) = (tabs[0].top(), tabs.iter().map(|r| r.bottom()).fold(0.0, f32::max));
    let mut labels = 0;
    let mut bad = Vec::new();
    for n in h.query_all_by(|n| n.bounding_box().is_some()) {
        let r = n.rect();
        let name = n.accesskit_node().label().unwrap_or_default();
        // left of the panel, the tabs themselves, and the panel and window around everything
        let is_tab = tabs.iter().any(|t| (t.min - r.min).length() < 0.5 && (t.max - r.max).length() < 0.5);
        if r.min.x < 1000.0 - snapedit_app::panels::RIGHT_PANEL_W - 0.5 || is_tab || r.top() < tabs_top - 0.5 {
            continue;
        }
        labels += 1;
        if r.top() < tabs_bottom {
            bad.push(format!("{name:?} {:?} at y {:.0}..{:.0}", n.accesskit_node().role(), r.top(), r.bottom()));
        }
    }
    assert!(labels >= 3, "the layers list drew {labels} widgets");
    assert!(bad.is_empty(), "over the tabs (which end at y {tabs_bottom:.0}):\n{}", bad.join("\n"));
}
