//! Selectors: one-of-n selection as hardware read at a glance. A runner
//! frames its choice on a rail; a dial points its nose at one. Both keep one
//! contract and one equation of motion: the value changes the instant the
//! hand decides, and the mechanism follows with its own inertia.

pub use brass_poolrooms::chrome::selector_motion as motion;
use motion::{HAMMER, HAMMER_PACE};
pub mod runner;

use brass_poolrooms::{
    chrome::{self, Dial, TypeRole},
    egui::{self, Pos2, Sense},
    water::{Surface, Wetness},
};

use self::runner::{Bed, Engraving, Runner, Spin};
use super::forge::swatch_bay;

/// A named part and where it presently stands, for an anatomy plate.
pub struct Landmark {
    pub name: &'static str,
    pub at: Pos2,
    /// Whether the part is captioned from above the mechanism.
    pub fore: bool,
}

/// Caption each landmark from a strip above or below the mechanism, on a
/// leader that follows the part as it moves.
fn caption(ui: &egui::Ui, strips: [egui::Rect; 2], mut landmarks: Vec<Landmark>) {
    let painter = ui.painter();
    let font = TypeRole::Annotation.monospace(ui.style());
    let leader = egui::Stroke::new(1.0, chrome::EDGE_STRONG.gamma_multiply(0.7));
    landmarks.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
    for (fore, strip) in [(true, strips[0]), (false, strips[1])] {
        let mut frontier = strip.left();
        for landmark in landmarks.iter().filter(|landmark| landmark.fore == fore) {
            let galley =
                painter.layout_no_wrap(landmark.name.to_owned(), font.clone(), chrome::MUTED);
            let left = (landmark.at.x - galley.size().x * 0.5).max(frontier);
            frontier = left + galley.size().x + 14.0;
            let top = strip.center().y - galley.size().y * 0.5;
            let foot = egui::pos2(
                left + galley.size().x * 0.5,
                if fore {
                    top + galley.size().y + 1.0
                } else {
                    top - 1.0
                },
            );
            let _ = painter.line_segment([foot, landmark.at], leader);
            let _ = painter.circle_filled(landmark.at, 1.5, chrome::EDGE_STRONG);
            painter.galley(egui::pos2(left, top), galley, chrome::MUTED);
        }
    }
}

/// One bay of the proof sheet: a mechanism, captioned as an anatomy plate
/// when `annotated`, over the value it presently holds.
fn bay(
    ui: &mut egui::Ui,
    title: &str,
    law: &str,
    annotated: bool,
    mechanism: impl FnOnce(&mut egui::Ui) -> (Vec<Landmark>, &'static str),
) {
    swatch_bay(ui, title, law, |ui| {
        let strip = |ui: &mut egui::Ui| {
            let size = egui::vec2(ui.available_width(), 20.0);
            ui.allocate_exact_size(size, Sense::hover()).0
        };
        let fore = annotated.then(|| strip(ui));
        let (landmarks, chosen) = mechanism(ui);
        if let Some(fore) = fore {
            let aft = strip(ui);
            caption(ui, [fore, aft], landmarks);
        }
        ui.add_space(6.0);
        let _ = ui.label(
            TypeRole::Label
                .text(format!("VALUE · {chosen}"))
                .color(chrome::HOT),
        );
    });
}

/// One runner on the proof sheet.
struct RunnerBay {
    title: &'static str,
    law: &'static str,
    spin: Spin,
    runner: Runner,
    value: usize,
}

impl RunnerBay {
    fn new(title: &'static str, law: &'static str, spin: Spin, value: usize) -> Self {
        Self {
            title,
            law,
            spin,
            runner: Runner::default(),
            value,
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        bay(ui, self.title, self.law, self.spin.scale > 1.0, |ui| {
            let landmarks =
                self.runner
                    .show(ui, water, self.title, &self.spin, &mut self.value, locked);
            let chosen = if self.spin.siding && self.value == 0 {
                "none"
            } else {
                self.spin
                    .options
                    .get(self.value)
                    .map_or("", |option| option.line)
            };
            (landmarks, chosen)
        });
    }
}

/// One dial on the proof sheet.
struct DialBay {
    title: &'static str,
    law: &'static str,
    options: &'static [&'static str],
    scale: f32,
    value: usize,
}

impl DialBay {
    fn new(
        title: &'static str,
        law: &'static str,
        options: &'static [&'static str],
        scale: f32,
        value: usize,
    ) -> Self {
        Self {
            title,
            law,
            options,
            scale,
            value,
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        bay(ui, self.title, self.law, self.scale > 1.0, |ui| {
            let response = ui
                .add_enabled_ui(!locked, |ui| {
                    Dial::new(&mut self.value, self.options)
                        .submerged(water.wetness() != Wetness::Dry)
                        .magnified(self.scale)
                        .show(ui)
                })
                .inner;
            water.dial(&response);
            let landmarks = response
                .landmarks()
                .into_iter()
                .map(|(name, at, fore)| Landmark { name, at, fore })
                .collect();
            (landmarks, self.options[self.value])
        });
    }
}

const PHENOTYPE: [Engraving; 3] = [
    Engraving::line("FAST"),
    Engraving::line("NORMAL"),
    Engraving::line("SLOW"),
];
const SMOKING: [Engraving; 4] = [
    Engraving::line("NEVER"),
    Engraving::line("LIGHT"),
    Engraving::line("MODERATE"),
    Engraving::line("HEAVY"),
];
const FIELDS: [Engraving; 5] = [
    Engraving::line("TEMP"),
    Engraving::line("WIND"),
    Engraving::line("GUST"),
    Engraving::line("PRECIP"),
    Engraving::line("CLOUD"),
];
const SUBSTANCES: [Engraving; 4] = [
    Engraving::glossed("CAFFEINE", "1,3,7-TMX"),
    Engraving::glossed("PARAXANTHINE", "1,7-DMX"),
    Engraving::glossed("THEOBROMINE", "3,7-DMX"),
    Engraving::glossed("THEOPHYLLINE", "1,3-DMX"),
];
const HORMONES: [Engraving; 5] = [
    Engraving::line("NO ORAL CONTRACEPTIVE"),
    Engraving::line("COMBINED ORAL CONTRACEPTIVE"),
    Engraving::line("PREGNANT, FIRST TRIMESTER"),
    Engraving::line("PREGNANT, SECOND TRIMESTER"),
    Engraving::line("PREGNANT, THIRD TRIMESTER"),
];
const SEX: [Engraving; 3] = [
    Engraving::line(""),
    Engraving::line("FEMALE"),
    Engraving::line("MALE"),
];
const WATCH: [&str; 3] = ["DAY", "DUSK", "NIGHT"];
const TIDE: [&str; 6] = [
    "DRY BENCH",
    "STILL",
    "RIPPLE",
    "SWELL",
    "STORM SURGE",
    "AS THE WEATHER HAS IT",
];
const REFRESH: [&str; 5] = [
    "ON DEMAND",
    "EVERY MINUTE",
    "WHEN THE LEDGER CHANGES",
    "HOURLY",
    "DAILY",
];
const UNITS: [&str; 2] = ["METRIC", "IMPERIAL"];
/// The smoking engravings again, as a dial's plaques.
const HABIT: [&str; 4] = [
    SMOKING[0].line,
    SMOKING[1].line,
    SMOKING[2].line,
    SMOKING[3].line,
];

/// One value shown by both mechanisms at once: each is a view of it, and
/// follows whatever moved it.
struct Twin {
    spin: Spin,
    runner: Runner,
    value: usize,
}

impl Twin {
    fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        bay(
            ui,
            "ONE VALUE, BOTH MECHANISMS",
            "each is a view of the same value: move either, and the other follows with its own inertia",
            false,
            |ui| {
                let _ = ui.horizontal(|ui| {
                    let _ = self.runner.show(
                        ui,
                        water,
                        "twin-runner",
                        &self.spin,
                        &mut self.value,
                        false,
                    );
                    ui.add_space(36.0);
                    let response = Dial::new(&mut self.value, &HABIT)
                        .submerged(water.wetness() != Wetness::Dry)
                        .show(ui);
                    water.dial(&response);
                });
                (Vec::new(), HABIT[self.value])
            },
        );
    }
}

/// The selector proof sheets: the runners, the dials, and one value that the
/// two kinds share.
pub struct Selectors {
    runners: [RunnerBay; 6],
    dials: [DialBay; 4],
    twin: Twin,
}

impl Default for Selectors {
    fn default() -> Self {
        let spin = Spin {
            options: &SMOKING,
            ladder: false,
            siding: false,
            bed: Bed::Abyss,
            scale: 1.0,
        };
        Self {
            runners: [
                RunnerBay::new(
                    "RUNNER ANATOMY AT TWICE SIZE",
                    "sapphire crystal in a bronze bezel, sliding by friction on two plain rails · a sheet grip off each long edge, flared, and bent round its rail into the void · a triangular detent, seated at every station in a punch mark struck in the corner of its rail · a tongue on each end that seats in a socket cut in its stanchion",
                    Spin {
                        options: &PHENOTYPE,
                        scale: 2.0,
                        ..spin
                    },
                    1,
                ),
                RunnerBay::new(
                    "BLACK BED",
                    "black recess, light ink · rails and stanchions stand in a hole cased with one strip of bent sheet, with void all round them and nothing beneath",
                    spin,
                    2,
                ),
                RunnerBay::new(
                    "LAMPLIT STENCIL",
                    "a black stencil over a lamp the runner carries beneath it",
                    Spin {
                        options: &FIELDS,
                        bed: Bed::Lamplit,
                        ..spin
                    },
                    1,
                ),
                RunnerBay::new(
                    "SLIDE RULE",
                    "bone scale, soot ink, two-line engraving",
                    Spin {
                        options: &SUBSTANCES,
                        bed: Bed::Bone,
                        ..spin
                    },
                    0,
                ),
                RunnerBay::new(
                    "LADDER",
                    "engravings too long to stand abreast stack down a vertical rail; type is never squeezed",
                    Spin {
                        options: &HORMONES,
                        ladder: true,
                        ..spin
                    },
                    0,
                ),
                RunnerBay::new(
                    "SIDING & LOCKOUT",
                    "no choice is a place: a hatched siding parks the runner · the grille fills the hand volume and leaves the state legible",
                    Spin {
                        options: &SEX,
                        siding: true,
                        bed: Bed::Bone,
                        ..spin
                    },
                    0,
                ),
            ],
            dials: [
                DialBay::new(
                    "DIAL ANATOMY AT TWICE SIZE",
                    "a bronze knob, fluted for the fingers and crowned, dished where one rivet holds it to its axle, carrying a triangular nose · its axle through a hole no wider than itself, so nothing stands round it but the panel · its detent and its hitch out of sight beneath it · stamped plaques, each with its nearest corner drawn out to where the nose meets it",
                    &WATCH,
                    2.0,
                    1,
                ),
                DialBay::new(
                    "SIX STATIONS",
                    "the most one dial carries · plaques of any length stand level round the dial, each with its nearest corner on its notch's bearing",
                    &TIDE,
                    1.0,
                    2,
                ),
                DialBay::new(
                    "FIVE STATIONS",
                    "an odd count stands one plaque straight above the spindle, centred on its bearing and clear of its neighbours · fewer stations keep the same pitch and the same click",
                    &REFRESH,
                    1.0,
                    0,
                ),
                DialBay::new(
                    "TWO STATIONS & LOCKOUT",
                    "the plunger's wire mesh, pillowed over the knob and the sweep of its nose · every wire's end beaten flat and screwed to the panel · the nose and the plaques stay legible through it",
                    &UNITS,
                    1.0,
                    0,
                ),
            ],
            twin: Twin {
                spin,
                runner: Runner::default(),
                value: 1,
            },
        }
    }
}

impl Selectors {
    /// Every runner, two abreast; the last stands under its Lockout Grille
    /// when `locked`.
    pub fn runner(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        let last = self.runners.len() - 1;
        ui.columns(2, |columns| {
            for (index, bay) in self.runners.iter_mut().enumerate() {
                let column = &mut columns[index % 2];
                bay.show(column, water, locked && index == last);
                column.add_space(10.0);
            }
        });
    }

    /// Every dial, two abreast; the last stands under its Lockout Grille when
    /// `locked`.
    pub fn dial(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        let last = self.dials.len() - 1;
        ui.columns(2, |columns| {
            for (index, bay) in self.dials.iter_mut().enumerate() {
                let column = &mut columns[index % 2];
                bay.show(column, water, locked && index == last);
                column.add_space(10.0);
            }
        });
    }

    /// One value on a runner and a dial at once.
    pub fn twin(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        self.twin.show(ui, water);
    }
}
