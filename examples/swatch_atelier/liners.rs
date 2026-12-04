//! A study of the casing's stock: how thin its sheet and how close its gaps
//! can be brought before a liner stops reading as bent sheet. Every cut
//! cases the same holes, a button's at each production gauge, so what a cut
//! costs is seen in the crown it leaves.

use brass_poolrooms::{
    chrome::{self, MechanismSize, Monoglyph, Symbol},
    egui::{self, Align, Layout, Sense, Vec2, vec2},
    water::Surface,
};

use super::{
    forge::{ForgeBatch, Liner, Sheet, beveled_slab},
    materials::finish,
};

/// What today's cast rim takes from each side of its hole.
const RIM: f32 = 1.0;
/// Room for one cut: its account, its three buttons, and one under the
/// loupe.
const BERTH: Vec2 = vec2(164.0, 250.0);
const LOUPE: f32 = 4.0;

/// One way of casing a hole: the stock its liner is bent from, and how far
/// the sheet stands off the sides of the hole.
struct Cut {
    name: &'static str,
    stock: Sheet,
    gap: f32,
}

impl Cut {
    /// What the casing takes from each side of its hole.
    fn takes(&self) -> f32 {
        self.gap + self.stock.gauge + self.stock.abut
    }
}

/// From the standard down. The last two are driven: the sheet bears on the
/// sides of its hole, which then shows only behind the round bends.
const CUTS: [Cut; 6] = [
    Cut {
        name: "STANDARD",
        stock: Sheet::STANDARD,
        gap: 0.8,
    },
    Cut {
        name: "CLOSE",
        stock: Sheet {
            abut: 0.6,
            ..Sheet::STANDARD
        },
        gap: 0.6,
    },
    Cut {
        name: "FINE",
        stock: Sheet {
            gauge: 0.5,
            abut: 0.5,
            ..Sheet::STANDARD
        },
        gap: 0.5,
    },
    Cut {
        name: "HAIR",
        stock: Sheet {
            gauge: 0.5,
            abut: 0.35,
            ..Sheet::STANDARD
        },
        gap: 0.35,
    },
    Cut {
        name: "DRIVEN",
        stock: Sheet {
            abut: 0.6,
            bend: 0.9,
            ..Sheet::STANDARD
        },
        gap: 0.0,
    },
    Cut {
        name: "DRIVEN FINE",
        stock: Sheet {
            gauge: 0.5,
            abut: 0.4,
            bend: 0.9,
            ..Sheet::STANDARD
        },
        gap: 0.0,
    },
];

/// Today's Monoglyph in its cast rim, then every cut beside it.
pub fn range(ui: &mut egui::Ui, water: &mut Surface) {
    let berth = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
        let _ = ui.allocate_ui_with_layout(BERTH, Layout::top_down(Align::LEFT), |ui| {
            ui.set_min_size(BERTH);
            add(ui);
        });
    };
    let crowns = |takes: f32| {
        MechanismSize::ALL
            .map(|size| format!("{:.1}", size.side() - 2.0 * takes))
            .join(" · ")
    };
    let _ = ui.horizontal_wrapped(|ui| {
        berth(ui, &mut |ui| {
            let _ = ui.label(chrome::eyebrow("TODAY · CAST RIM"));
            let _ = ui.label(chrome::muted(format!("{RIM:.1} pt a side")));
            let _ = ui.label(chrome::muted("one cast rim"));
            let _ = ui.label(chrome::muted(format!("crowns {}", crowns(RIM))));
            ui.add_space(6.0);
            let _ = ui.horizontal(|ui| {
                for size in MechanismSize::ALL {
                    let button = Monoglyph::symbol(Symbol::Add).size(size).show(ui);
                    water.monoglyph(&button);
                }
            });
        });
        for cut in &CUTS {
            berth(ui, &mut |ui| {
                let _ = ui.label(chrome::eyebrow(cut.name));
                let _ = ui.label(chrome::muted(format!("{:.1} pt a side", cut.takes())));
                let _ = ui.label(chrome::muted(format!(
                    "{:.2} · {:.1} · {:.2}",
                    cut.gap, cut.stock.gauge, cut.stock.abut,
                )));
                let _ = ui.label(chrome::muted(format!("crowns {}", crowns(cut.takes()))));
                ui.add_space(6.0);
                let _ = ui.horizontal(|ui| {
                    for size in MechanismSize::ALL {
                        button(ui, cut, size.side(), 1.0);
                    }
                });
                ui.add_space(6.0);
                button(ui, cut, MechanismSize::Medium.side(), LOUPE);
            });
        }
    });
}

/// A plain crown in a hole `side` across, cased by `cut`.
fn button(ui: &mut egui::Ui, cut: &Cut, side: f32, scale: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat((side + 2.0) * scale), Sense::hover());
    let half = side * 0.5 - cut.takes();
    let crown = beveled_slab(0.0, 0.0, half, half, -1.0, 1.2, 0.9);
    let mut batch = ForgeBatch::with_scale(rect.center(), scale);
    Liner::from(cut.stock.casing([half; 2], cut.gap)).fit(&mut batch);
    batch.shadow(&crown, 0.0, 110);
    batch.forge(&crown, finish::CAST);
    batch.paint(ui.painter());
}
