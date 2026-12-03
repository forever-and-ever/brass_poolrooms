//! Native Foundry judgment surfaces. This module is development apparatus,
//! feature-gated out of production dependencies, and rendered by the same
//! egui/WGPU path as shipped mechanisms.

use std::{
    fmt::{Debug, Display},
    hash::Hash,
    ops::RangeInclusive,
    sync::Arc,
};

use crate::{
    chrome::{
        self, Blank, Candidate, Charge, Finish, Floor, ForgedMesh, ForgedVertex, Lay, Mark,
        MechanismSize, Monoglyph, MonoglyphFinish, Pressing, Punch, Rail, Rig, Symbol,
    },
    egui::{
        self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
        Vec2, emath::Numeric,
    },
};

type BakedVertex = ForgedVertex;
type BakedMesh = ForgedMesh;

#[derive(Clone, Copy)]
struct BakedStudyCell {
    button: BakedMesh,
    plate: BakedMesh,
}

mod material_atlas {
    use super::{BakedMesh, BakedStudyCell, BakedVertex};

    include!(concat!(env!("OUT_DIR"), "/material_study_atlas.rs"));
}

/// The marks that try a punch hardest, and the two plainest for a control.
const TRIAL_SYMBOLS: [Symbol; 9] = [
    Symbol::Add,
    Symbol::Confirm,
    Symbol::Settings,
    Symbol::Save,
    Symbol::Rename,
    Symbol::Delete,
    Symbol::Heart,
    Symbol::Export,
    Symbol::Visibility,
];

/// Charges to start from, named for the alloys they are drawn after.
const ALLOYS: [(&str, Charge); 9] = [
    ("PRODUCTION", charge([104, 86, 58], [196, 170, 124])),
    ("YELLOW", charge([132, 99, 35], [238, 202, 103])),
    ("CARTRIDGE 70/30", charge([126, 100, 44], [236, 208, 120])),
    ("NAVAL", charge([118, 96, 40], [228, 204, 112])),
    ("MUNTZ 60/40", charge([140, 114, 52], [240, 220, 140])),
    ("ALUMINIUM BRONZE", charge([128, 108, 56], [226, 206, 140])),
    ("GILDING 95/5", charge([128, 84, 44], [226, 170, 110])),
    ("PHOSPHOR BRONZE", charge([118, 88, 58], [214, 176, 128])),
    ("NICKEL SILVER", charge([112, 106, 88], [214, 208, 186])),
];

const fn charge(body: [u8; 3], glint: [u8; 3]) -> Charge {
    Charge { body, glint }
}

/// Rigs to start from.
const RIGS: [(&str, Rig); 5] = [
    ("BLACK ROOM", rig(100, 0, 0, 0, 0, 0)),
    ("OVERHEAD CARD", rig(100, 0, 100, 100, 0, 0)),
    ("FURNACE LINE", rig(100, 0, 0, 0, 100, 0)),
    ("DARK FIELD", DARK_FIELD),
    ("RAKED", rig(30, 150, 40, 0, 0, 10)),
];

const DARK_FIELD: Rig = rig(60, 100, 140, 60, 0, 0);

const fn rig(key: u8, rake: u8, card: u8, strip: u8, furnace: u8, fill: u8) -> Rig {
    Rig {
        key,
        rake,
        card,
        strip,
        furnace,
        fill,
        exposure: 100,
    }
}

/// Punches to start from, each with the account of its making.
const PUNCHES: [(&str, &str, Punch); 4] = [
    (
        "STAMPED AND BLACKED",
        "a rolled punch · blacking flooded in and wiped off the face",
        STAMPED_AND_BLACKED,
    ),
    (
        "STAMPED BARE",
        "the same punch · the recess left as it fell",
        punch(100, 120, 0, 0),
    ),
    (
        "HAND STAMPED",
        "driven deep and never dressed · the upset left standing · blacked",
        punch(130, 70, 30, 80),
    ),
    (
        "CUT SHARP",
        "no roll: an engraver's line, the control for every punch · blacked",
        punch(100, 0, 0, 90),
    ),
];

const STAMPED_AND_BLACKED: Punch = punch(100, 120, 0, 90);

const fn punch(depth: u8, roll: u8, upset: u8, blacking: u8) -> Punch {
    Punch {
        depth,
        roll,
        upset,
        blacking,
        fitted: true,
    }
}

/// One part's metal: an alloy and its temper.
#[derive(Clone, Copy, PartialEq)]
struct Pour {
    alloy: Charge,
    /// Degrees the alloy's hue is turned toward green, and the percentages
    /// its chroma and its body's lightness are scaled by.
    hue: i8,
    chroma: u8,
    value: u8,
}

impl Pour {
    const fn of(alloy: usize) -> Self {
        Self {
            alloy: ALLOYS[alloy].1,
            hue: 0,
            chroma: 100,
            value: 100,
        }
    }

    /// The alloy as its temper leaves it.
    fn charge(self) -> Charge {
        self.alloy.tempered(
            f32::from(self.hue).to_radians(),
            f32::from(self.chroma) / 100.0,
            f32::from(self.value) / 100.0,
        )
    }
}

/// A whole setting of the register: the metal of whatever a hand moves, of
/// the plaques that name things and of what a part is let into, how a face
/// was left, the rig over it and the punch that marks it.
#[derive(Clone, Copy, PartialEq)]
struct Look {
    actuator: Pour,
    label: Pour,
    casing: Pour,
    face: Finish,
    rig: Rig,
    punch: Punch,
    relief: ReliefLaw,
}

/// Looks to start from.
const LOOKS: [(&str, Look); 7] = [
    (
        "TONED BRASS",
        look(
            [2; 3],
            finish(Lay::Across, 50, 35, 45, 40),
            DARK_FIELD,
            STAMPED_AND_BLACKED,
            ReliefLaw::ByFinish,
        ),
    ),
    (
        "BRIGHT BRASS",
        look(
            [1; 3],
            finish(Lay::Across, 40, 35, 30, 10),
            rig(100, 0, 100, 100, 0, 0),
            punch(100, 100, 0, 95),
            ReliefLaw::ByFinish,
        ),
    ),
    (
        "KEY PLATE",
        look(
            [2; 3],
            finish(Lay::Across, 50, 35, 45, 45),
            DARK_FIELD,
            STAMPED_AND_BLACKED,
            ReliefLaw::Proud,
        ),
    ),
    (
        "OLD BRONZE",
        look(
            [0; 3],
            finish(Lay::Down, 40, 35, 45, 70),
            DARK_FIELD,
            punch(100, 100, 0, 90),
            ReliefLaw::Proud,
        ),
    ),
    (
        "NICKEL",
        look(
            [8; 3],
            finish(Lay::Tumbled, 60, 50, 30, 25),
            DARK_FIELD,
            STAMPED_AND_BLACKED,
            ReliefLaw::ByFinish,
        ),
    ),
    (
        "RAKED BARE",
        look(
            [3; 3],
            finish(Lay::Across, 60, 35, 60, 55),
            rig(30, 150, 40, 0, 0, 10),
            punch(100, 120, 20, 0),
            ReliefLaw::Sunk,
        ),
    ),
    (
        "THREE METALS",
        look(
            [4, 2, 0],
            finish(Lay::Across, 50, 35, 45, 40),
            DARK_FIELD,
            STAMPED_AND_BLACKED,
            ReliefLaw::ByFinish,
        ),
    ),
];

/// A look whose actuators, labels and casings are of those alloys.
const fn look(
    [actuator, label, casing]: [usize; 3],
    face: Finish,
    rig: Rig,
    punch: Punch,
    relief: ReliefLaw,
) -> Look {
    Look {
        actuator: Pour::of(actuator),
        label: Pour::of(label),
        casing: Pour::of(casing),
        face,
        rig,
        punch,
        relief,
    }
}

const fn finish(lay: Lay, tooth: u8, polish: u8, waviness: u8, patina: u8) -> Finish {
    Finish {
        lay,
        tooth,
        polish,
        waviness,
        patina,
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Bench {
    #[default]
    Forge,
    Punches,
    Legacy,
    Mandate,
}

impl Bench {
    const ALL: [Self; 4] = [Self::Forge, Self::Punches, Self::Legacy, Self::Mandate];

    const fn name(self) -> &'static str {
        match self {
            Self::Forge => "JUDGMENT SURFACE",
            Self::Punches => "PUNCHES",
            Self::Legacy => "PRODUCTION CONTROL",
            Self::Mandate => "WORKING MANDATE",
        }
    }
}

/// Which side of a mark's outline the punch sinks.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum ReliefLaw {
    Sunk,
    Proud,
    /// Bare and void marks sunk; an enamel screened into a field round a
    /// proud mark, because colour needs area.
    ByFinish,
}

impl ReliefLaw {
    const ALL: [(&str, Self); 3] = [
        ("SUNK", Self::Sunk),
        ("PROUD IN A SUNK FIELD", Self::Proud),
        ("BY FINISH", Self::ByFinish),
    ];
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum FinishLaw {
    #[default]
    Semantic,
    BrightCut,
    Void,
    Danger,
    Love,
}

impl FinishLaw {
    const ALL: [(&str, Self); 5] = [
        ("SEMANTIC", Self::Semantic),
        ("BRIGHT CUT", Self::BrightCut),
        ("VOID", Self::Void),
        ("DANGER", Self::Danger),
        ("LOVE", Self::Love),
    ];

    const fn resolve(self, symbol: Symbol) -> MonoglyphFinish {
        match self {
            Self::Semantic => symbol.default_finish(),
            Self::BrightCut => MonoglyphFinish::BrightCut,
            Self::Void => MonoglyphFinish::Void,
            Self::Danger => MonoglyphFinish::Danger,
            Self::Love => MonoglyphFinish::Love,
        }
    }
}

/// Persistent state for the feature-gated Foundry Optics Atelier.
pub struct FoundryOpticsAtelier {
    bench: Bench,
    symbol: Symbol,
    look: Look,
    finish: FinishLaw,
}

impl Default for FoundryOpticsAtelier {
    fn default() -> Self {
        Self {
            bench: Bench::Forge,
            symbol: Symbol::Settings,
            look: LOOKS[0].1,
            finish: FinishLaw::Semantic,
        }
    }
}

impl FoundryOpticsAtelier {
    /// Render one complete atelier pass inside the caller's scroll surface.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let _title = ui.label(chrome::title("FOUNDRY OPTICS ATELIER"));
        let _law = ui.label(chrome::muted(
            "native-scale verdicts · every part one lit surface resolved to device pixels · egui and WGPU composite",
        ));
        ui.add_space(12.0);
        self.register(ui);
        ui.add_space(12.0);
        let _tabs = ui.horizontal_wrapped(|ui| {
            for bench in Bench::ALL {
                let _tab = ui.selectable_value(&mut self.bench, bench, bench.name());
            }
        });
        ui.add_space(18.0);

        match self.bench {
            Bench::Forge => self.forge_bench(ui),
            Bench::Punches => self.punch_bench(ui),
            Bench::Legacy => legacy_bench(ui),
            Bench::Mandate => working_mandate(ui),
        }
    }

    fn register(&mut self, ui: &mut egui::Ui) {
        let _panel = egui::Frame::new()
            .fill(chrome::SURFACE)
            .stroke(Stroke::new(1.0_f32, chrome::EDGE_STRONG))
            .inner_margin(12)
            .show(ui, |ui| {
                let _title = ui.label(chrome::eyebrow("CENTRAL FOUNDRY REGISTER"));
                ui.add_space(8.0);

                axis(ui, "LOOK", |ui| choices(ui, &mut self.look, LOOKS));
                note(
                    ui,
                    "a look sets every dial below at once · start from the nearest and move the dials",
                );

                for (part, pour) in [
                    ("ACTUATOR", &mut self.look.actuator),
                    ("LABEL", &mut self.look.label),
                    ("CASING", &mut self.look.casing),
                ] {
                    axis(ui, part, |ui| choices(ui, &mut pour.alloy, ALLOYS));
                    rails(ui, |ui| {
                        dial(ui, "HUE", &mut pour.hue, -16..=16, 1.0, "°");
                        dial(ui, "CHROMA", &mut pour.chroma, 50..=150, 5.0, "%");
                        dial(ui, "VALUE", &mut pour.value, 60..=140, 5.0, "%");
                        let Charge { body, glint } = pour.charge();
                        let _poured = ui.label(chrome::muted(format!(
                            "BODY {} · GLINT {}",
                            hex(body),
                            hex(glint)
                        )));
                    });
                }
                note(
                    ui,
                    "each part is poured apart: ACTUATOR whatever a hand moves · LABEL the plaques that name things · CASING what a part is let into · an alloy is a body colour and a mirror tint · HUE turns both from red toward green · CHROMA greys or enriches them · VALUE darkens or pales the body"
                );

                axis(ui, "FACE", |ui| {
                    choices(
                        ui,
                        &mut self.look.face.lay,
                        [
                            ("TUMBLED", Lay::Tumbled),
                            ("DRAWN ACROSS", Lay::Across),
                            ("DRAWN DOWN", Lay::Down),
                        ],
                    );
                });
                rails(ui, |ui| {
                    dial(ui, "TOOTH", &mut self.look.face.tooth, 0..=100, 5.0, "%");
                    dial(ui, "POLISH", &mut self.look.face.polish, 0..=100, 5.0, "%");
                    dial(ui, "WAVINESS", &mut self.look.face.waviness, 0..=100, 5.0, "%");
                    dial(ui, "PATINA", &mut self.look.face.patina, 0..=100, 5.0, "%");
                });
                note(
                    ui,
                    "the lay is the direction the finishing tool's scratches run · TOOTH is their depth · POLISH the fineness of the last abrasive · WAVINESS how far a hand-dressed face undulates out of flat · PATINA the oxide left wherever neither handling nor the punch has rubbed it off",
                );

                axis(ui, "LIGHT RIG", |ui| choices(ui, &mut self.look.rig, RIGS));
                rails(ui, |ui| {
                    dial(ui, "KEY", &mut self.look.rig.key, 0..=150, 5.0, "%");
                    dial(ui, "RAKE", &mut self.look.rig.rake, 0..=150, 5.0, "%");
                    dial(ui, "FILL", &mut self.look.rig.fill, 0..=150, 5.0, "%");
                    dial(ui, "EXPOSURE", &mut self.look.rig.exposure, 50..=150, 5.0, "%");
                });
                rails(ui, |ui| {
                    dial(ui, "CARD", &mut self.look.rig.card, 0..=150, 5.0, "%");
                    dial(ui, "STRIP", &mut self.look.rig.strip, 0..=150, 5.0, "%");
                    dial(ui, "FURNACE", &mut self.look.rig.furnace, 0..=150, 5.0, "%");
                });
                note(
                    ui,
                    "KEY the foundry's lamp, 60° above the top horizon · RAKE a soft box low over the left · FILL an even dome · CARD a white card overhead · STRIP an upright strip to the right · FURNACE a hot line below · card, strip and soft box light only what is tilted toward them",
                );

                axis(ui, "PUNCH", |ui| {
                    for (name, _, punch) in PUNCHES {
                        let _choice = ui.selectable_value(&mut self.look.punch, punch, name);
                    }
                });
                rails(ui, |ui| {
                    dial(ui, "DEPTH", &mut self.look.punch.depth, 20..=160, 10.0, "");
                    dial(ui, "ROLL", &mut self.look.punch.roll, 0..=160, 10.0, "");
                    dial(ui, "UPSET", &mut self.look.punch.upset, 0..=60, 5.0, "");
                    dial(ui, "BLACKING", &mut self.look.punch.blacking, 0..=100, 5.0, "%");
                });
                note(
                    ui,
                    "in hundredths of a point · DEPTH the floor below the crown · ROLL the radius the punch drags the crown's edge down at · UPSET the metal thrown up round the mark · BLACKING what a wiped recess still holds",
                );
                axis(ui, "STEMS", |ui| {
                    choices(
                        ui,
                        &mut self.look.punch.fitted,
                        [("AS DRAWN", false), ("FITTED TO THE RASTER", true)],
                    );
                });
                axis(ui, "RELIEF", |ui| choices(ui, &mut self.look.relief, ReliefLaw::ALL));
                axis(ui, "FINISH", |ui| choices(ui, &mut self.finish, FinishLaw::ALL));
            });
    }

    fn forge_bench(&mut self, ui: &mut egui::Ui) {
        heading(
            ui,
            "SHARED GEOMETRY COUPONS",
            "Each coupon at its actual size and under a 3× loupe, in the actuator's alloy and the selected face and rig.",
        );
        coupons(ui, self.candidate(), self.look.casing.charge());
        ui.add_space(18.0);
        heading(
            ui,
            "LOUPE",
            "One mark at its three gauges, each beside the same device pixels four times over.",
        );
        self.trial_axis(ui);
        ui.add_space(10.0);
        let _loupe = ui.horizontal_wrapped(|ui| {
            for size in MechanismSize::ALL {
                let pressing = self.pressing(
                    Blank::Plunger(size),
                    self.symbol,
                    self.look.punch,
                    self.look.relief,
                );
                let berth = ("mark", self.symbol.name(), size);
                let _actual = press(ui, berth, pressing, 1.0);
                ui.add_space(6.0);
                let _loupe = press(ui, berth, pressing, 4.0);
                ui.add_space(22.0);
            }
        });
        ui.add_space(18.0);
        heading(
            ui,
            "FITTED",
            "The three metals at once: the crown in a casing of bent sheet and, beside it, the plaque that names it. Each gauge at its actual size, then four times over.",
        );
        let abreast = Layout::left_to_right(Align::Center).with_main_wrap(true);
        let room = Vec2::new(ui.available_width(), 4.0 * MechanismSize::Large.side());
        let _fitted = ui.allocate_ui_with_layout(room, abreast, |ui| {
            for size in MechanismSize::ALL {
                for loupe in [1.0, 4.0] {
                    for (part, blank) in [
                        ("cased", Blank::Cased(size)),
                        ("plaque", Blank::Plaque(size)),
                    ] {
                        let pressing =
                            self.pressing(blank, self.symbol, self.look.punch, self.look.relief);
                        let _part = press(ui, (part, self.symbol.name(), size), pressing, loupe);
                        ui.add_space(4.0 * loupe);
                    }
                    ui.add_space(6.0);
                }
                ui.add_space(16.0);
            }
        });
        ui.add_space(18.0);
        self.witness(ui);
    }

    fn punch_bench(&mut self, ui: &mut egui::Ui) {
        heading(
            ui,
            "PUNCHES",
            "Every punch sunk and proud in the selected alloy, face, rig and finish: the three gauges, and Medium under a 4× loupe. Select one to send it to the register.",
        );
        self.trial_axis(ui);
        ui.add_space(14.0);
        for (name, account, punch) in PUNCHES {
            // Sunk beside proud, where the page has room for two cells.
            let abreast = ui.available_width() >= 2.0 * Self::PUNCH_CELL;
            let layout = if abreast {
                Layout::left_to_right(Align::TOP)
            } else {
                Layout::top_down(Align::LEFT)
            };
            let _row = ui.with_layout(layout, |ui| {
                for (relief_name, relief) in [ReliefLaw::ALL[0], ReliefLaw::ALL[1]] {
                    self.punch_cell(ui, name, account, punch, relief_name, relief);
                }
            });
            ui.add_space(8.0);
        }
    }

    /// Room for one punch cell.
    const PUNCH_CELL: f32 = 430.0;

    fn punch_cell(
        &mut self,
        ui: &mut egui::Ui,
        name: &str,
        account: &str,
        punch: Punch,
        relief_name: &str,
        relief: ReliefLaw,
    ) {
        let selected = self.look.punch == punch && self.look.relief == relief;
        let _cell = egui::Frame::new()
            .fill(chrome::SURFACE)
            .stroke(Stroke::new(
                if selected { 1.5 } else { 1.0 },
                if selected { chrome::HOT } else { chrome::EDGE },
            ))
            .inner_margin(10)
            .show(ui, |ui| {
                let _column = ui.vertical(|ui| {
                    ui.set_width(400.0);
                    if ui
                        .selectable_label(selected, format!("{name} · {relief_name}"))
                        .clicked()
                    {
                        self.look.punch = punch;
                        self.look.relief = relief;
                    }
                    let _account = ui.label(chrome::muted(account));
                    ui.add_space(7.0);
                    let _gauges = ui.horizontal(|ui| {
                        for size in MechanismSize::ALL {
                            let pressing =
                                self.pressing(Blank::Plunger(size), self.symbol, punch, relief);
                            let berth = ("punch", name, relief, self.symbol.name(), size);
                            let _actual = press(ui, berth, pressing, 1.0);
                            ui.add_space(9.0);
                            if size == MechanismSize::Medium {
                                let _loupe = press(ui, berth, pressing, 4.0);
                                ui.add_space(9.0);
                            }
                        }
                    });
                });
            });
    }

    fn trial_axis(&mut self, ui: &mut egui::Ui) {
        let _symbols = ui.horizontal_wrapped(|ui| {
            let _label = ui.label(chrome::eyebrow("MARK"));
            for symbol in TRIAL_SYMBOLS {
                let _choice = ui.selectable_value(&mut self.symbol, symbol, symbol.name());
            }
        });
    }

    fn witness(&self, ui: &mut egui::Ui) {
        heading(
            ui,
            "COMPLETE SYMBOL WITNESS",
            "Medium is the primary reading gauge. Every mark is sunk by the selected punch under the selected relief and finish. A gauge scored through is one the mark refuses, shown here only to be judged.",
        );
        let column_count = witness_columns(ui);
        let band = Symbol::ALL.len().div_ceil(column_count);
        ui.columns(column_count, |columns| {
            for (column, symbols) in columns.iter_mut().zip(Symbol::ALL.chunks(band)) {
                gauge_header(column);
                column.add_space(8.0);
                for &symbol in symbols {
                    self.witness_row(column, symbol);
                    column.add_space(7.0);
                }
            }
        });
        ui.add_space(14.0);
        let _warning = egui::Frame::new()
            .fill(chrome::SURFACE)
            .stroke(Stroke::new(1.0_f32, chrome::EDGE))
            .inner_margin(10)
            .show(ui, |ui| {
                admission(ui);
            });
    }

    fn witness_row(&self, ui: &mut egui::Ui, symbol: Symbol) {
        let _row = ui.horizontal(|ui| {
            let _name = ui.add_sized(
                [84.0, MechanismSize::Large.side()],
                egui::Label::new(chrome::eyebrow(symbol.name())),
            );
            for size in MechanismSize::ALL {
                let _cell = egui::Frame::new()
                    .fill(if size == MechanismSize::Medium {
                        chrome::SURFACE
                    } else {
                        Color32::TRANSPARENT
                    })
                    .inner_margin(4)
                    .show(ui, |ui| {
                        let response = press(
                            ui,
                            ("mark", symbol.name(), size),
                            self.pressing(
                                Blank::Plunger(size),
                                symbol,
                                self.look.punch,
                                self.look.relief,
                            ),
                            1.0,
                        );
                        if size < symbol.least_gauge() {
                            score_refused(ui, response.rect);
                        }
                        let _hover = response.on_hover_text(format!(
                            "{} · {} · {}",
                            symbol.name(),
                            size_name(size),
                            self.finish.resolve(symbol).name(),
                        ));
                    });
            }
        });
    }

    /// The actuator's metal under the selected face and rig.
    fn candidate(&self) -> Candidate {
        Candidate {
            charge: self.look.actuator.charge(),
            finish: self.look.face,
            rig: self.look.rig,
        }
    }

    /// `blank` marked with `symbol`, each part of it in its own metal: a
    /// plaque in the label's, anything else in the actuator's, and whatever
    /// cases it in the casing's.
    fn pressing(&self, blank: Blank, symbol: Symbol, punch: Punch, relief: ReliefLaw) -> Pressing {
        let floor = match self.finish.resolve(symbol) {
            MonoglyphFinish::BrightCut => Floor::Bare,
            MonoglyphFinish::Void => Floor::Void,
            MonoglyphFinish::Danger => Floor::Danger,
            MonoglyphFinish::Love => Floor::Love,
        };
        let metal = match blank {
            Blank::Plaque(_) => self.look.label,
            _ => self.look.actuator,
        };
        Pressing {
            blank,
            mark: Some(Mark {
                glyph: symbol.glyph(),
                proud: match relief {
                    ReliefLaw::Sunk => false,
                    ReliefLaw::Proud => true,
                    ReliefLaw::ByFinish => matches!(floor, Floor::Danger | Floor::Love),
                },
                floor,
                punch,
            }),
            stock: Candidate {
                charge: metal.charge(),
                ..self.candidate()
            },
            casing: self.look.casing.charge(),
        }
    }
}

/// One row of the register: its name, then whatever `fill` lays beside it.
fn axis(ui: &mut egui::Ui, label: &str, fill: impl FnOnce(&mut egui::Ui)) {
    let _axis = ui.horizontal_wrapped(|ui| {
        let _label = ui.add_sized([84.0, 18.0], egui::Label::new(chrome::eyebrow(label)));
        fill(ui);
    });
}

/// One row of the register's rails, under the names of the row above. On a
/// page too narrow for them abreast, the rails run on beneath.
fn rails(ui: &mut egui::Ui, fill: impl FnOnce(&mut egui::Ui)) {
    let _rails = ui.horizontal_top(|ui| {
        ui.add_space(84.0);
        let _run = ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                // A rail is taller than its name: the row is given its
                // height before the first name is centred in it.
                ui.set_min_height(40.0);
                fill(ui);
            })
        });
    });
}

/// Named settings of `selected`, each taken whole.
fn choices<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    selected: &mut T,
    options: impl IntoIterator<Item = (&'static str, T)>,
) {
    for (name, option) in options {
        let _choice = ui.selectable_value(selected, option, name);
    }
}

/// Room for one dial: its name, its rail and its reading.
const DIAL: f32 = 224.0;

/// A rail over one quantity in steps of `step`, named before it and read
/// out after.
fn dial<N: Numeric + Display>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut N,
    span: RangeInclusive<N>,
    step: f64,
    unit: &str,
) {
    let stations = ((span.end().to_f64() - span.start().to_f64()) / step).round() as u16 + 1;
    // The name, the rail and the reading stand as one, and wrap as one.
    let _dial = ui.allocate_ui_with_layout(
        Vec2::new(DIAL, 40.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            let _label = ui.add_sized([66.0, 18.0], egui::Label::new(chrome::eyebrow(label)));
            let _rail = Rail::new(value, span)
                .detents(stations)
                .pass_wheel()
                .width(96.0)
                .show(ui);
            let _reading = ui.add_sized(
                [38.0, 18.0],
                egui::Label::new(chrome::muted(format!("{value}{unit}"))),
            );
        },
    );
}

fn note(ui: &mut egui::Ui, text: &str) {
    let _note = ui.label(chrome::muted(text));
    ui.add_space(8.0);
}

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn heading(ui: &mut egui::Ui, title: &str, law: &str) {
    let _title = ui.label(chrome::title(title));
    let _law = ui.label(chrome::muted(law));
    ui.add_space(14.0);
}

fn coupons(ui: &mut egui::Ui, stock: Candidate, casing: Charge) {
    let _bed = egui::Frame::new()
        .fill(chrome::SURFACE)
        .stroke(Stroke::new(1.0_f32, chrome::EDGE))
        .inner_margin(12)
        .show(ui, |ui| {
            let _row = ui.horizontal_wrapped(|ui| {
                for (name, blank) in [
                    ("CROWN", Blank::Plunger(MechanismSize::Large)),
                    ("BEVEL", Blank::Plate),
                    ("BALL", Blank::Ball),
                    ("BARREL", Blank::Barrel),
                    ("SCREW", Blank::Screw),
                ] {
                    let _coupon = ui.vertical(|ui| {
                        let _name = ui.label(chrome::eyebrow(name));
                        ui.add_space(6.0);
                        let _pair = ui.horizontal(|ui| {
                            let pressing = Pressing {
                                blank,
                                mark: None,
                                stock,
                                casing,
                            };
                            let _actual = press(ui, ("coupon", name), pressing, 1.0);
                            ui.add_space(8.0);
                            let _loupe = press(ui, ("coupon", name), pressing, 3.0);
                        });
                    });
                    ui.add_space(26.0);
                }
            });
        });
}

/// Lay `pressing` in the berth `berth` names, every device pixel of it
/// `loupe` pixels wide. Two cells naming one berth show one raster.
fn press(
    ui: &mut egui::Ui,
    berth: impl Hash + Debug,
    pressing: Pressing,
    loupe: f32,
) -> egui::Response {
    let span = pressing.blank.half() * 2.0;
    let (rect, response) = ui.allocate_exact_size(span * loupe, Sense::hover());
    let pixels_per_point = ui.pixels_per_point();
    // A blank an odd number of device pixels across is centred in a pixel,
    // an even one on a pixel edge, so that its own edges fall on the raster.
    let snap = |centre: f32, span: f32| {
        let phase = if ((span * pixels_per_point).round() as u32).is_multiple_of(2) {
            0.0
        } else {
            0.5
        };
        ((centre * pixels_per_point - phase).round() + phase) / pixels_per_point
    };
    let centre = Pos2::new(snap(rect.center().x, span.x), snap(rect.center().y, span.y));
    chrome::paint_pressing(
        ui.painter(),
        rect.expand(1.0),
        centre,
        egui::Id::new(berth),
        pressing,
        loupe,
    );
    response
}

fn production_witness(ui: &mut egui::Ui) {
    heading(
        ui,
        "COMPLETE SYMBOL WITNESS",
        "Every cell is a live production Monoglyph. Medium is the primary reading gauge. A gauge scored through is one the mark refuses: no Monoglyph can be forged there.",
    );
    let column_count = witness_columns(ui);
    let band = Symbol::ALL.len().div_ceil(column_count);
    ui.columns(column_count, |columns| {
        for (column, symbols) in columns.iter_mut().zip(Symbol::ALL.chunks(band)) {
            gauge_header(column);
            column.add_space(8.0);
            for &symbol in symbols {
                symbol_row(column, symbol);
                column.add_space(7.0);
            }
        }
    });

    ui.add_space(14.0);
    let _warning = egui::Frame::new()
        .fill(chrome::SURFACE)
        .stroke(Stroke::new(1.0_f32, chrome::EDGE))
        .inner_margin(10)
        .show(ui, |ui| {
            admission(ui);
            let _body = ui.label(chrome::muted(
                "No minimum-size policy is encoded yet. Settings, save, rename, delete, and other fine dies must earn Small individually; authored gauge-specific cuts are admissible.",
            ));
        });
}

/// Score through a gauge its mark refuses.
fn score_refused(ui: &egui::Ui, rect: Rect) {
    let _score = ui.painter().line_segment(
        [rect.left_bottom(), rect.right_top()],
        Stroke::new(1.0_f32, chrome::MUTED),
    );
}

/// The armory's compatibility matrix, said once beneath either witness.
fn admission(ui: &mut egui::Ui) {
    let refused = Symbol::ALL
        .into_iter()
        .filter(|symbol| symbol.least_gauge() > MechanismSize::Small)
        .map(Symbol::name)
        .collect::<Vec<_>>()
        .join(", ");
    let _title = ui.label(chrome::eyebrow("GLYPH COMPATIBILITY"));
    let _body = ui.label(chrome::muted(format!(
        "Refused at Small: {refused}. Every mark is admitted at Medium and Large. A refused die carries strokes and counters finer than a device pixel at that gauge; recut it for Small and it may be admitted."
    )));
}

/// How many columns of the symbol witness the page has room for: three at
/// most, each a symbol's name and its three gauges.
fn witness_columns(ui: &egui::Ui) -> usize {
    const COLUMN: f32 = 260.0;
    ((ui.available_width() / COLUMN) as usize).clamp(1, 3)
}

fn gauge_header(ui: &mut egui::Ui) {
    let _legend = ui.horizontal(|ui| {
        let _spacer = ui.add_sized([84.0, 12.0], egui::Label::new(""));
        for (size, name) in [
            (MechanismSize::Small, "S · 20"),
            (MechanismSize::Medium, "M · 24"),
            (MechanismSize::Large, "L · 32"),
        ] {
            let width = size.side() + 12.0;
            let _name = ui.add_sized([width, 12.0], egui::Label::new(chrome::eyebrow(name)));
        }
    });
}

fn symbol_row(ui: &mut egui::Ui, symbol: Symbol) {
    let _row = ui.horizontal(|ui| {
        let _name = ui.add_sized(
            [84.0, MechanismSize::Large.side()],
            egui::Label::new(chrome::eyebrow(symbol.name())),
        );
        for size in MechanismSize::ALL {
            let _cell = egui::Frame::new()
                .fill(if size == MechanismSize::Medium {
                    chrome::SURFACE
                } else {
                    Color32::TRANSPARENT
                })
                .inner_margin(4)
                .show(ui, |ui| {
                    if size < symbol.least_gauge() {
                        let (rect, _refused) =
                            ui.allocate_exact_size(Vec2::splat(size.side()), Sense::hover());
                        score_refused(ui, rect);
                        return;
                    }
                    let _button = Monoglyph::symbol(symbol)
                        .size(size)
                        .show(ui)
                        .on_hover_text(format!("{} · {}", symbol.name(), size_name(size)));
                });
        }
    });
}

const fn size_name(size: MechanismSize) -> &'static str {
    match size {
        MechanismSize::Small => "SMALL",
        MechanismSize::Medium => "MEDIUM",
        MechanismSize::Large => "LARGE",
    }
}

fn legacy_bench(ui: &mut egui::Ui) {
    production_witness(ui);
    ui.add_space(24.0);
    let production = material_coordinate(
        material_atlas::PRODUCTION_ROW,
        material_atlas::PRODUCTION_COLUMN,
    );
    heading(
        ui,
        "DARK-BRONZE MATERIAL LAW",
        &format!(
            "Fixed eye and 60° key · identical 32 pt plunger and plate · {production} is production · native WGPU output"
        ),
    );
    let size = Vec2::new(ui.available_width(), 560.0);
    let (canvas, _response) = ui.allocate_exact_size(size, Sense::hover());
    paint_material_matrix(&ui.painter_at(canvas), canvas);
    ui.add_space(8.0);
    let _caveat = ui.label(chrome::muted(
        "This inherited forge varies heuristic Blinn-Phong contrast and exposure. It remains the production witness, not the new linear-light brass hypothesis.",
    ));
}

fn paint_material_matrix(painter: &egui::Painter, canvas: Rect) {
    const LABEL_WIDTH: f32 = 168.0;
    const HEADER_HEIGHT: f32 = 58.0;
    const ROW_HEIGHT: f32 = 98.0;
    const GUTTER: f32 = 7.0;

    let grid_left = canvas.left() + LABEL_WIDTH;
    let grid_width = canvas.width() - LABEL_WIDTH;
    let column_width = (grid_width
        - GUTTER * material_atlas::COLUMN_COUNT.saturating_sub(1) as f32)
        / material_atlas::COLUMN_COUNT as f32;
    let ctx = painter.ctx();
    let style = ctx.style_of(ctx.theme());
    let label_font = chrome::TypeRole::Label.monospace(&style);
    let small_font = chrome::TypeRole::Annotation.monospace(&style);
    let cell_font = chrome::TypeRole::Label.monospace(&style);

    let _contrast = painter.text(
        Pos2::new(canvas.left(), canvas.top() + 12.0),
        Align2::LEFT_TOP,
        "SPECULAR CONTRAST ↓",
        label_font.clone(),
        chrome::HOT,
    );
    let _exposure = painter.text(
        Pos2::new(grid_left, canvas.top() + 12.0),
        Align2::LEFT_TOP,
        "GAMMA-SPACE EXPOSURE →",
        label_font.clone(),
        chrome::HOT,
    );

    for column in 0..material_atlas::COLUMN_COUNT {
        let center_x = grid_left + column as f32 * (column_width + GUTTER) + column_width * 0.5;
        let exposure = material_atlas::EXPOSURES[column];
        let _heading = painter.text(
            Pos2::new(center_x, canvas.top() + 31.0),
            Align2::CENTER_TOP,
            format!("{} · {exposure:.2}×", column + 1),
            label_font.clone(),
            chrome::TEXT,
        );
        let _production = painter.text(
            Pos2::new(center_x, canvas.top() + 46.0),
            Align2::CENTER_TOP,
            if column == material_atlas::PRODUCTION_COLUMN {
                "PRODUCTION"
            } else {
                ""
            },
            small_font.clone(),
            chrome::HOT,
        );
    }

    for row in 0..material_atlas::ROW_COUNT {
        let top = canvas.top() + HEADER_HEIGHT + row as f32 * (ROW_HEIGHT + GUTTER);
        let letter = (b'A' + row as u8) as char;
        let _row = painter.text(
            Pos2::new(canvas.left(), top + 27.0),
            Align2::LEFT_CENTER,
            format!("{letter}  {}", material_atlas::ROW_NAMES[row]),
            label_font.clone(),
            if row == material_atlas::PRODUCTION_ROW {
                chrome::HOT
            } else {
                chrome::TEXT
            },
        );
        let _exponent = painter.text(
            Pos2::new(canvas.left(), top + 45.0),
            Align2::LEFT_CENTER,
            format!("GLINT n = {:.0}", material_atlas::GLINT_EXPONENTS[row]),
            small_font.clone(),
            chrome::MUTED,
        );
        for column in 0..material_atlas::COLUMN_COUNT {
            let left = grid_left + column as f32 * (column_width + GUTTER);
            let cell =
                Rect::from_min_size(Pos2::new(left, top), Vec2::new(column_width, ROW_HEIGHT));
            paint_material_cell(painter, cell, row, column, cell_font.clone());
        }
    }
}

fn paint_material_cell(
    painter: &egui::Painter,
    cell: Rect,
    row: usize,
    column: usize,
    font: FontId,
) {
    let production =
        row == material_atlas::PRODUCTION_ROW && column == material_atlas::PRODUCTION_COLUMN;
    let _bed = painter.rect_filled(cell, 1.0, chrome::SURFACE);
    let _edge = painter.rect_stroke(
        cell,
        1.0,
        Stroke::new(
            if production { 1.5 } else { 1.0 },
            if production {
                chrome::HOT
            } else {
                chrome::EDGE
            },
        ),
        StrokeKind::Inside,
    );

    let origin_y = cell.top() + 42.0;
    let button_origin = Pos2::new(cell.center().x - 27.0, origin_y);
    let plate_origin = Pos2::new(cell.center().x + 27.0, origin_y);
    let socket = Rect::from_center_size(button_origin, Vec2::splat(32.0));
    let _void = painter.rect_filled(socket, 1.0, Color32::from_rgb(2, 2, 3));
    paint_mesh(
        painter,
        socket.shrink(1.0),
        material_atlas::BUTTON_SHADOW,
        button_origin,
    );
    paint_mesh(
        painter,
        cell.shrink(1.0),
        material_atlas::PLATE_SHADOW,
        plate_origin,
    );
    let candidate = material_atlas::CELLS[row * material_atlas::COLUMN_COUNT + column];
    paint_mesh(painter, socket.shrink(1.0), candidate.button, button_origin);
    paint_mesh(painter, cell.shrink(1.0), candidate.plate, plate_origin);
    let _rim = painter.rect_stroke(
        socket,
        1.0,
        Stroke::new(1.0_f32, chrome::EDGE),
        StrokeKind::Inside,
    );
    let _coordinate = painter.text(
        Pos2::new(cell.center().x, cell.bottom() - 9.0),
        Align2::CENTER_CENTER,
        if production {
            format!("{} · PRODUCTION", material_coordinate(row, column))
        } else {
            material_coordinate(row, column)
        },
        font,
        if production {
            chrome::HOT
        } else {
            chrome::MUTED
        },
    );
}

fn paint_mesh(painter: &egui::Painter, clip: Rect, baked: BakedMesh, origin: Pos2) {
    let mut mesh = egui::Mesh::default();
    baked.stamp(&mut mesh, origin);
    let _mesh = painter
        .with_clip_rect(clip)
        .add(Shape::mesh(Arc::new(mesh)));
}

fn material_coordinate(row: usize, column: usize) -> String {
    let letter = (b'A' + row as u8) as char;
    format!("{letter}{}", column + 1)
}

fn working_mandate(ui: &mut egui::Ui) {
    heading(
        ui,
        "WORKING HYPOTHESIS",
        "A stamped mark is read by three tones, and a small one only if each has a device pixel to itself. This is the current research vector, not a production decision.",
    );
    mandate(
        ui,
        "ONE SURFACE",
        "A crown, the mark punched into it and the scratches its finishing left are one field of heights. Every device pixel is resolved from samples of that field, each lit by the rig past whatever stands in its way. Nothing is a stencil laid over something else.",
    );
    mandate(
        ui,
        "THREE TONES",
        "A mark reads as stamped where three tones meet: the face in the middle, blacking below it and a burnished lip above it. A face exposed to the top of the film leaves the lip no headroom, and the mark reads as printed. Patina on the face and lights that miss it buy that headroom.",
    );
    mandate(
        ui,
        "DIE ROLL",
        "An eye at infinity never sees an upright wall. What shows a stamping is the crown's edge dragged down round the punch and burnished by it. It lies outside the stroke, which therefore keeps its floor, and it must run about a device pixel to be seen at all.",
    );
    mandate(
        ui,
        "FITTED STEMS",
        "A stem that straddles two rows of pixels is grey in both. Each stem is moved to stand on pixel edges a whole number of pixels wide, and the outline between stems follows, as a typeface is fitted to a small size. Curves and diagonals keep their drawn weight.",
    );
    mandate(
        ui,
        "DARK FIELD",
        "A card, a strip and a soft box are seen only in reflection: they light whatever is tilted toward them and leave a flat face alone. The key alone lights the face and the lip alike and flattens the stamping.",
    );
    mandate(
        ui,
        "LAY",
        "The lay is the direction a finishing tool's scratches run. Coarse scratches show as streaks; finer ones only spread a highlight across themselves. It replaces the tool-mark axis, which changed that spread on a crown with one normal and so could not be seen.",
    );
    mandate(
        ui,
        "ALLOY",
        "A charge is a body colour and a mirror tint. The register's alloys are starting points drawn after real ones; the temper dials move between them, and the reading beside the dials is the charge to freeze. Three parts are poured apart: whatever a hand moves, the plaques that name things, and what a part is let into.",
    );
    mandate(
        ui,
        "AUTHORED DIES",
        "The Unicode scalar names the action; it need not remain the final outline. Fine symbols may require independent S/M/L cuts, and some may lawfully reject Small.",
    );
    mandate(
        ui,
        "JUDGMENT SURFACE",
        "Actual-size native WGPU is authoritative. The loupe repeats the same device pixels and diagnoses raster structure only. Browser publication remains gated on fixed-DPR native/browser image comparison.",
    );
}

fn mandate(ui: &mut egui::Ui, name: &str, body: &str) {
    let _row = egui::Frame::new()
        .fill(chrome::SURFACE)
        .stroke(Stroke::new(1.0_f32, chrome::EDGE))
        .inner_margin(12)
        .show(ui, |ui| {
            let _name = ui.label(chrome::eyebrow(name));
            let _body = ui.label(chrome::muted(body));
        });
    ui.add_space(8.0);
}
