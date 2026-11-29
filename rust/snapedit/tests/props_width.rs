//! The Properties tab fits its panel for every tool, with and without a selected object and with the Advanced section
//! open: a row wider than the panel pushes the rest of the panel out of view (the labels lose their first letters and
//! the values their last ones).

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use snapcore::gdip::pt;
use snapcore::image::Image;
use snapedit_app::canvas::{Canvas, Mods, Tool};
use snapedit_app::doc::Document;
use snapedit_app::props::PropsPanel;
use snapedit_app::styles::QuickStyleStore;

/// The window's size and the right panel's width, as in the app (`app/mod.rs`).
const WIN: egui::Vec2 = egui::vec2(1000.0, 1400.0);
const PANEL_W: f32 = 296.0;

struct State {
    cv: Canvas,
    props: PropsPanel,
    qs: QuickStyleStore,
    panel: egui::Rect,
}

fn canvas(tool: Tool, draw: bool) -> Canvas {
    let mut c = Canvas::default();
    (c.view_w, c.view_h) = (700, 700);
    c.docs.push(Document::from_image(Image::new(800, 600, 0xFFFFFFFF), "t"));
    c.set_document(Some(0));
    c.set_tool(tool);
    if draw {
        let (a, b) = (c.to_screen(pt(200.0, 200.0)), c.to_screen(pt(400.0, 320.0)));
        c.on_down(a, false, Mods::default());
        c.on_move(((a.0 + b.0) / 2, (a.1 + b.1) / 2), Mods::default());
        c.on_move(b, Mods::default());
        c.on_up(b, Mods::default());
        let n = c.doc().unwrap().st.objs.len();
        if n > 0 {
            c.select_objects(&[n - 1]);
        }
    }
    c
}

/// The widgets of the panel that stick out of it, by name.
fn overflow(tool: Tool, draw: bool) -> Vec<String> {
    let mut props = PropsPanel::new();
    props.set_advanced(true);
    let state = State { cv: canvas(tool, draw), props, qs: QuickStyleStore::load(), panel: egui::Rect::NOTHING };
    let mut h = Harness::builder().with_size(WIN).with_accessibility_check(false).build_ui_state(
        |ui, s: &mut State| {
            snapui::install_fonts(ui.ctx());
            snapui::theme::apply(ui.ctx());
            egui::Panel::right("AnyCaptureRight").exact_size(PANEL_W).resizable(false).show(ui, |ui| {
                s.panel = ui.max_rect();
                egui::ScrollArea::vertical().show(ui, |ui| s.props.ui(ui, &mut s.cv, &mut s.qs));
            });
            egui::CentralPanel::default().show(ui, |_| {});
        },
        state,
    );
    h.run_steps(4);
    let inner = h.state().panel;
    let (left, right) = (WIN.x - PANEL_W, WIN.x);
    let mut out = Vec::new();
    if inner.min.x < left - 0.5 || inner.max.x > right + 0.5 {
        out.push(format!("the panel's content spans x {:.0}..{:.0}", inner.min.x, inner.max.x));
    }
    for n in h.query_all_by(|n| n.bounding_box().is_some()) {
        let r = n.rect();
        // the window, the central panel and whatever sits left of the panel
        if r.width() <= 0.0 || r.max.x <= left + 0.5 || r.min.x <= 0.5 {
            continue;
        }
        if r.min.x < left - 0.5 || r.max.x > right + 0.5 {
            let name = n.accesskit_node().label().unwrap_or_default();
            out.push(format!("{name:?} {:?} at x {:.0}..{:.0}", n.accesskit_node().role(), r.min.x, r.max.x));
        }
    }
    out
}

#[test]
fn every_tools_properties_fit_the_panel_in_every_language() {
    snapui::fixed_look_for_tests();
    let lang = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lang");
    let mut bad = Vec::new();
    let fonts = std::path::Path::new(&std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts");
    for (code, _) in snapcore::i18n::LANGUAGES {
        // Windows Server (the CI runner) may lack the fonts of the Indic scripts and of Chinese (snapui::install_fonts)
        let font = match code { "hi" | "bn" => Some("Nirmala.ttc"), "zh" => Some("msyh.ttc"), _ => None };
        if let Some(f) = font.filter(|f| !fonts.join(f).exists()) {
            eprintln!("{code} skipped: {f} is not installed");
            continue;
        }
        snapcore::i18n::load(code, &lang);
        for t in Tool::ALL {
            for draw in [false, true] {
                // the first widget out of place names the row; the ones after it only follow it
                if let Some(o) = overflow(t, draw).into_iter().next() {
                    bad.push(format!("{code} {:?}{}: {o}", t, if draw { " (object selected)" } else { "" }));
                }
            }
        }
    }
    assert!(bad.is_empty(), "wider than the panel:
{}", bad.join("
"));
}
