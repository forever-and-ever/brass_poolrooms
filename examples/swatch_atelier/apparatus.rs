//! The Atelier's own apparatus: what stands round an exhibit and what drives
//! a study, as distinct from the elements and media exhibited.

use std::ops::RangeInclusive;

use brass_poolrooms::{
    chrome::{self, MechanismSize, Monoglyph, Rail, Symbol, TypeRole},
    egui::{self, Align, Layout, vec2},
    water::Surface,
};

use super::switchgear::{Fitting, yoke_toggle};

/// A slug as it is shown: its words, spaced and capital.
pub fn spoken(slug: &str) -> String {
    slug.replace('-', " ").to_uppercase()
}

/// A production plate that strikes the water: whether it was struck.
pub fn plate(ui: &mut egui::Ui, water: &mut Surface, legend: &str) -> bool {
    let plate = ui.button(legend);
    chrome::tension(ui, &plate);
    if plate.clicked() {
        water.click(plate.rect);
    }
    plate.clicked()
}

/// One choice among `names`, as a rank of production plates of which the
/// chosen is the pressed.
pub fn choice(ui: &mut egui::Ui, water: &mut Surface, names: &[&str], chosen: &mut usize) {
    let _rank = ui.horizontal_wrapped(|ui| {
        for (index, name) in names.iter().enumerate() {
            let option = ui.selectable_value(chosen, index, *name);
            if option.clicked() {
                water.click(option.rect);
            }
        }
    });
}

/// One continuous variable of a study: its name, the rail that sets it, its
/// present value, and, wherever that has left `production`, the way back.
pub fn variable(
    ui: &mut egui::Ui,
    water: &mut Surface,
    name: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    production: f32,
) {
    let span = range.end() - range.start();
    let places = match span {
        span if span >= 100.0 => 0,
        span if span >= 10.0 => 1,
        _ => 2,
    };
    let height = MechanismSize::Small.side();
    let _ = ui.horizontal(|ui| {
        let _ = ui.allocate_ui_with_layout(
            vec2(118.0, height),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_width(118.0);
                ui.label(chrome::eyebrow(name))
            },
        );
        let rail = Rail::new(value, range).width(220.0).show(ui);
        water.rail(&rail);
        let _ = ui.allocate_ui_with_layout(
            vec2(58.0, height),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.set_min_width(58.0);
                ui.label(TypeRole::Label.text(format!("{value:.places$}")))
            },
        );
        if (*value - production).abs() > span * 0.004 {
            let restore = Monoglyph::symbol(Symbol::Restore)
                .size(MechanismSize::Small)
                .show(ui)
                .on_hover_text(format!("production · {production:.places$}"));
            water.monoglyph(&restore);
            if restore.clicked() {
                *value = production;
            }
        }
    });
}

/// A sheet that cannot be made narrower. On a page too narrow for it, it
/// scrolls across rather than spill off the page.
pub fn across<R>(ui: &mut egui::Ui, sheet: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::ScrollArea::horizontal()
        .id_salt(sheet)
        .show(ui, add)
        .inner
}

/// The frame every exhibit stands in: its name, its mark, its law, and the
/// one Lockout toggle of an exhibit that can be locked out. Returns where
/// the frame came to stand.
pub fn exhibit<R>(
    ui: &mut egui::Ui,
    water: &mut Surface,
    name: &str,
    subject: Option<&str>,
    law: &str,
    lock: Option<&mut bool>,
    add: impl FnOnce(&mut egui::Ui, &mut Surface) -> R,
) -> egui::Rect {
    egui::Frame::new()
        .fill(chrome::SURFACE)
        .stroke(egui::Stroke::new(1.0, chrome::EDGE))
        .corner_radius(2)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let _ = ui.horizontal(|ui| {
                let _ = ui.label(chrome::title(spoken(name)));
                ui.add_space(10.0);
                let _ = match subject {
                    Some(path) => ui.label(chrome::eyebrow(format!("PRODUCTION · {path}"))),
                    None => ui.label(chrome::eyebrow("EXPERIMENTAL").color(chrome::HOT)),
                };
                if let Some(locked) = lock {
                    let _ = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        yoke_toggle(
                            ui,
                            water,
                            ("lockout", name),
                            locked,
                            Fitting::free(["LOCKED", "FREE"]),
                        )
                    });
                }
            });
            if !law.is_empty() {
                let _ = ui.label(chrome::muted(law));
            }
            ui.add_space(10.0);
            add(ui, water)
        })
        .response
        .rect
}
