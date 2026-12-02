//! Selectors: one-of-n selection as hardware read at a glance. A runner
//! frames its choice on a rail; a dial points its nose at one. Both keep one
//! contract and one equation of motion: the value changes the instant the
//! hand decides, and the mechanism follows with its own inertia.

mod dial;
mod motion;
mod runner;

use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, Pos2, Sense},
    water::Surface,
};

use self::{
    dial::{Dial, Rose},
    runner::{Arrest, Bed, Drive, Engraving, Runner, Spin},
};
use super::{
    forge::{swatch_bay, tab_heading},
    switchgear::{Fitting, yoke_toggle},
};

/// Water impulse of a stop struck at the drive's full pace, and the closing
/// pace beneath which a touch is silent.
const HAMMER: f32 = 0.5;
const HAMMER_PACE: f32 = 30.0;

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

/// What a kind of selector is for, heading its column.
fn role(ui: &mut egui::Ui, kind: &str, province: &str) {
    let _ = ui.label(chrome::eyebrow(kind));
    let _ = ui.scope(|ui| {
        ui.set_max_width(ui.available_width() - 28.0);
        let _ = ui.label(chrome::muted(province));
    });
    ui.add_space(8.0);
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

    fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface, fitted: bool, locked: bool) {
        bay(ui, self.title, self.law, self.spin.scale > 1.0, |ui| {
            let landmarks = self.runner.show(
                ui,
                water,
                self.title,
                &self.spin,
                &mut self.value,
                fitted,
                locked,
            );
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
    rose: Rose,
    dial: Dial,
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
            rose: Rose::new(options, scale),
            dial: Dial::default(),
            value,
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        bay(ui, self.title, self.law, self.rose.magnified(), |ui| {
            let landmarks =
                self.dial
                    .show(ui, water, self.title, &self.rose, &mut self.value, locked);
            (landmarks, self.rose.option(self.value))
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
    rose: Rose,
    dial: Dial,
    value: usize,
}

impl Twin {
    fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface, fitted: bool) {
        bay(
            ui,
            "10 · ONE VALUE, BOTH MECHANISMS",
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
                        fitted,
                        false,
                    );
                    ui.add_space(36.0);
                    let _ =
                        self.dial
                            .show(ui, water, "twin-dial", &self.rose, &mut self.value, false);
                });
                (Vec::new(), self.rose.option(self.value))
            },
        );
    }
}

/// The selector proof sheet: runners down one column, dials down the other,
/// and under both one value that the two kinds share.
pub struct SelectorsTab {
    /// Whether the cord runners' trench covers are screwed down.
    fitted: bool,
    /// Whether the last bay of each column stands under its Lockout Grille.
    locked: bool,
    runners: [RunnerBay; 6],
    dials: [DialBay; 4],
    twin: Twin,
}

impl Default for SelectorsTab {
    fn default() -> Self {
        let spin = Spin {
            options: &SMOKING,
            ladder: false,
            siding: false,
            bed: Bed::Abyss,
            drive: Drive::Rack,
            arrest: Arrest::Sprung,
            scale: 1.0,
        };
        Self {
            fitted: false,
            locked: false,
            runners: [
                RunnerBay::new(
                    "00 · RUNNER ANATOMY AT TWICE SIZE",
                    "sapphire crystal in a bronze bezel · ball detent on a notched comb · four pinions riding two racks on edge · coil-sprung buffers",
                    Spin {
                        options: &PHENOTYPE,
                        scale: 2.0,
                        ..spin
                    },
                    1,
                ),
                RunnerBay::new(
                    "01 · RACK RUNNER",
                    "black recess, light ink · the ways are racks toothed toward the eye, and a pinion at each corner of the frame rides them on edge · coil-sprung buffers",
                    spin,
                    2,
                ),
                RunnerBay::new(
                    "02 · CORD RUNNER",
                    "lamp carriage under a stencil · tuning cord over capstan and idler, sprung at the clamp · rubber bumpers",
                    Spin {
                        options: &FIELDS,
                        bed: Bed::Lamplit,
                        drive: Drive::Cord,
                        arrest: Arrest::Rubber,
                        ..spin
                    },
                    1,
                ),
                RunnerBay::new(
                    "03 · SLIDE RULE",
                    "bone scale, soot ink, two-line engraving · tuning cord · water dashpots that vent a jet and creep back",
                    Spin {
                        options: &SUBSTANCES,
                        bed: Bed::Bone,
                        drive: Drive::Cord,
                        arrest: Arrest::Dashpot,
                        ..spin
                    },
                    0,
                ),
                RunnerBay::new(
                    "04 · LADDER",
                    "engravings too long to stand abreast stack down a vertical rail; type is never squeezed · rack runner",
                    Spin {
                        options: &HORMONES,
                        ladder: true,
                        ..spin
                    },
                    0,
                ),
                RunnerBay::new(
                    "05 · SIDING & LOCKOUT",
                    "no choice is a place: a hatched siding parks the runner · the grille fills the hand volume and leaves the state legible",
                    Spin {
                        options: &SEX,
                        siding: true,
                        bed: Bed::Bone,
                        arrest: Arrest::Rubber,
                        ..spin
                    },
                    0,
                ),
            ],
            dials: [
                DialBay::new(
                    "06 · DIAL ANATOMY AT TWICE SIZE",
                    "a bronze knob, fluted for the fingers and crowned, dished where one rivet holds it to its axle, carrying a triangular nose · its axle through a hole no wider than itself, so nothing stands round it but the panel · its detent and its hitch out of sight beneath it · stamped plaques, each with its nearest corner drawn out to where the nose meets it",
                    &WATCH,
                    2.0,
                    1,
                ),
                DialBay::new(
                    "07 · SIX STATIONS",
                    "the most one dial carries · plaques of any length stand level round the dial, each with its nearest corner on its notch's bearing",
                    &TIDE,
                    1.0,
                    2,
                ),
                DialBay::new(
                    "08 · FIVE STATIONS",
                    "an odd count stands one plaque straight above the spindle, centred on its bearing and clear of its neighbours · fewer stations keep the same pitch and the same click",
                    &REFRESH,
                    1.0,
                    0,
                ),
                DialBay::new(
                    "09 · TWO STATIONS & LOCKOUT",
                    "the plunger's wire mesh, pillowed over the knob and the sweep of its nose · every wire's end beaten flat and screwed to the panel · the nose and the plaques stay legible through it",
                    &UNITS,
                    1.0,
                    0,
                ),
            ],
            twin: Twin {
                spin,
                runner: Runner::default(),
                rose: Rose::new(&HABIT, 1.0),
                dial: Dial::default(),
                value: 1,
            },
        }
    }
}

impl SelectorsTab {
    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        tab_heading(
            ui,
            "SELECTORS · ONE OF N",
            "click an option, drag the mechanism, or focus it and use the arrow keys · the value changes at once and the mechanism follows with its own inertia · flip WET/DRY to change the crystal's bend and every ring-down",
        );
        let _ = ui.horizontal(|ui| {
            let _ = ui.label(chrome::eyebrow("TRENCH COVERS"));
            let _ = yoke_toggle(
                ui,
                water,
                "selector-covers",
                &mut self.fitted,
                Fitting::free(["FITTED", "LIFTED"]),
            );
            ui.add_space(28.0);
            let _ = ui.label(chrome::eyebrow("LOCKOUT GRILLES"));
            let _ = yoke_toggle(
                ui,
                water,
                "selector-lockout",
                &mut self.locked,
                Fitting::free(["LOCKED", "FREE"]),
            );
        });
        ui.add_space(10.0);
        ui.columns(2, |columns| {
            let [rail, rose] = columns else {
                return;
            };
            role(
                rail,
                "RUNNER",
                "for a choice that changes what the page shows: a tab, a mode, a subject · the frame makes the chosen engraving the loudest thing on the rail",
            );
            let last = self.runners.len() - 1;
            for (index, bay) in self.runners.iter_mut().enumerate() {
                bay.show(rail, water, self.fitted, self.locked && index == last);
                rail.add_space(10.0);
            }
            role(
                rose,
                "DIAL",
                "for an ambient setting, turned seldom and read at a glance · every plaque keeps its full length and equal weight; the nose alone carries the choice",
            );
            let last = self.dials.len() - 1;
            for (index, bay) in self.dials.iter_mut().enumerate() {
                bay.show(rose, water, self.locked && index == last);
                rose.add_space(10.0);
            }
        });
        self.twin.show(ui, water, self.fitted);
    }
}
