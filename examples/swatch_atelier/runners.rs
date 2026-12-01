//! Runners: one-of-n selection as a slide-rule runner. A bronze-framed
//! sapphire window rides two ways over an engraved bed and frames the chosen
//! engraving. The frame is the selection; the crystal is its ornament.

mod assembly;
mod motion;
mod optics;
mod spin;
mod works;

use brass_foundry::Vec3;
use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, FontId, Key, Sense},
    water::{Poke, Surface, Wetness},
};

use self::{
    assembly::{Inscription, Landmark, Works},
    motion::{Carriage, Motion, PACE, Track},
    optics::{AIR, Crystal, SAPPHIRE, WATER},
    spin::{
        AREA_PER_IMPULSE, Arrest, Bed, Drive, Engraving, Gauge, IMPULSE_CEILING, REACH, SEAT, Spin,
        WAY,
    },
    works::Bench,
};
use super::{
    forge::{frame_dt, refusal_ping, swatch_bay, tab_heading},
    switchgear::compact_bat_toggle,
};

/// Travel, in screen points, gathered before one wake is sent to the water.
const WAKE_QUANTUM: f32 = 1.5;
/// Water impulse of a stop struck at the drive's full pace, and the closing
/// pace beneath which a touch is silent.
const HAMMER: f32 = 0.5;
const HAMMER_PACE: f32 = 30.0;
/// Water impulse per screen point of dashpot piston travel.
const JET: f32 = 0.3;

/// A runner's whole moving state.
#[derive(Default)]
pub struct Runner {
    carriage: Option<Carriage>,
    /// Offset of the hand from the carriage while it hauls.
    grip: Option<f32>,
    /// Travel not yet surrendered to the water.
    swept: f32,
}

impl Runner {
    /// Lay out, drive, and paint one runner, and report where its parts
    /// stand. `value` indexes the spin's options and changes the instant the
    /// hand decides, never when the carriage arrives.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        water: &mut Surface,
        id: impl egui::AsIdSalt,
        spin: &Spin,
        value: &mut usize,
        fitted: bool,
        locked: bool,
    ) -> Vec<Landmark> {
        let scale = spin.scale;
        let scaled = |mut font: FontId| {
            font.size *= scale;
            font
        };
        let line_font = scaled(TypeRole::Label.monospace(ui.style()));
        let gloss_font = scaled(TypeRole::Annotation.monospace(ui.style()));
        let inscriptions = spin
            .options
            .iter()
            .map(|engraving| Inscription::set(ui.painter(), *engraving, &line_font, &gloss_font))
            .collect::<Vec<_>>();
        let largest = inscriptions
            .iter()
            .fold(egui::Vec2::ZERO, |size, inscription| {
                size.max(inscription.size())
            })
            / scale;
        let gauge = Gauge::strike(
            spin,
            if spin.ladder {
                [largest.y, largest.x]
            } else {
                [largest.x, largest.y]
            },
        );

        // The mechanism allocates its whole painted envelope, cast shadow included.
        let along = gauge.plate_along();
        let across = gauge.plate_across();
        let shade = 2.5;
        let (size, origin) = if spin.ladder {
            (
                egui::vec2(across[1] - across[0], along[1] - along[0] + shade),
                egui::vec2(across[1], -along[0]),
            )
        } else {
            (
                egui::vec2(along[1] - along[0], across[1] - across[0] + shade),
                egui::vec2(-along[0], -across[0]),
            )
        };
        let (envelope, _) = ui.allocate_exact_size(size * scale, Sense::hover());
        let bench = Bench::new(envelope.min + origin * scale, scale, spin.ladder);
        let hold = gauge.bed + WAY + 1.0;
        let reach = bench.rect(
            Vec3::new(gauge.ends[0], -hold, 0.0),
            Vec3::new(gauge.ends[1], hold, 0.0),
        );
        let response = ui.interact(reach, ui.make_persistent_id(id), Sense::click_and_drag());

        let wet = water.wetness() != Wetness::Dry;
        let track = Track {
            stations: &gauge.stations,
            reach: gauge.reach(),
            stop: spin.arrest.law(),
            wet,
        };
        *value = (*value).min(gauge.stations.len().saturating_sub(1));
        let station = |index: usize| gauge.stations.get(index).copied().unwrap_or(0.0);
        let mut carriage = self
            .carriage
            .unwrap_or_else(|| Carriage::parked(station(*value)));

        let pointer = response.interact_pointer_pos().map(|pos| bench.along(pos));
        if locked {
            self.grip = None;
            if response.clicked() || response.drag_started() {
                refusal_ping(water, reach);
            }
        } else {
            let half = gauge.outline()[0];
            self.steer(
                ui,
                &response,
                pointer,
                carriage.place,
                &track,
                half,
                spin.ladder,
                value,
            );
        }
        let hand = self.grip.zip(pointer).map(|(grip, pointer)| pointer - grip);
        let motion = carriage.advance(frame_dt(ui.ctx()), &track, station(*value), hand);
        self.carriage = Some(carriage);
        if motion.live {
            ui.ctx().request_repaint();
        }
        self.wake(water, &bench, &gauge, spin, carriage.place, motion);

        let works = Works {
            spin,
            gauge: &gauge,
            bench: &bench,
            carriage,
            seat: track.seat(carriage.place),
            lens: Crystal {
                index: SAPPHIRE / if wet { WATER } else { AIR },
                seat: SEAT,
            },
            gripped: response.hovered() || response.dragged(),
        };
        if ui.is_rect_visible(envelope) {
            works.paint(ui.painter(), &inscriptions, fitted, locked);
        }
        works.landmarks()
    }

    /// Read the hand. A press grips the runner where it was taken, or by its
    /// centre when taken elsewhere; release commits the station the carriage
    /// then stands nearest, whatever momentum it carries. A click or a key
    /// commits at once.
    fn steer(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        pointer: Option<f32>,
        place: f32,
        track: &Track<'_>,
        half: f32,
        ladder: bool,
        value: &mut usize,
    ) {
        if response.drag_started()
            && let Some(pointer) = pointer
        {
            let offset = pointer - place;
            self.grip = Some(if offset.abs() <= half { offset } else { 0.0 });
        }
        if response.drag_stopped() && self.grip.take().is_some() {
            *value = track.nearest(place);
        } else if response.clicked()
            && let Some(pointer) = pointer
        {
            *value = track.nearest(pointer);
            response.request_focus();
        }
        if response.has_focus() {
            let (back, forth) = if ladder {
                (Key::ArrowUp, Key::ArrowDown)
            } else {
                (Key::ArrowLeft, Key::ArrowRight)
            };
            let last = track.stations.len().saturating_sub(1);
            ui.input(|input| {
                if input.key_pressed(back) {
                    *value = value.saturating_sub(1);
                }
                if input.key_pressed(forth) {
                    *value = (*value + 1).min(last);
                }
                if input.key_pressed(Key::Home) {
                    *value = 0;
                }
                if input.key_pressed(Key::End) {
                    *value = last;
                }
            });
        }
        chrome::tension(ui, response);
    }

    /// Surrender this frame's motion to the water.
    fn wake(
        &mut self,
        water: &mut Surface,
        bench: &Bench,
        gauge: &Gauge,
        spin: &Spin,
        place: f32,
        motion: Motion,
    ) {
        let scale = spin.scale;
        let sweep = |impulse: f32, heading: f32| {
            if spin.ladder {
                Poke::drag(impulse, heading)
            } else {
                Poke::slide(impulse, heading)
            }
        };
        // The frame and its crystal trap the water beneath them: the runner
        // displaces as one solid of its whole outline.
        let outline = gauge.outline();
        self.swept += motion.travel;
        if self.swept.abs() * scale >= WAKE_QUANTUM {
            let area = self.swept.abs() * 2.0 * outline[1] * scale * scale;
            water.poke(
                bench.rect(
                    Vec3::new(place - outline[0], -outline[1], 0.0),
                    Vec3::new(place + outline[0], outline[1], 0.0),
                ),
                sweep(
                    (area / AREA_PER_IMPULSE).min(IMPULSE_CEILING),
                    self.swept.signum(),
                ),
            );
            self.swept = 0.0;
        }
        for (side, outward) in [(0_usize, -1.0_f32), (1, 1.0)] {
            let stop = bench.rect(
                Vec3::new(gauge.ends[side] - outward * REACH, -4.0, 0.0),
                Vec3::new(gauge.ends[side], 4.0, 0.0),
            );
            // A struck stop hammers the water the carriage was pushing.
            if motion.struck[side] > HAMMER_PACE {
                water.poke(stop, Poke::ring(HAMMER * motion.struck[side] / PACE));
            }
            // A dashpot's piston can only close by venting its barrel.
            if spin.arrest == Arrest::Dashpot && motion.vented[side] > 0.02 {
                water.poke(
                    stop,
                    sweep((JET * motion.vented[side] * scale).min(1.0), outward),
                );
            }
        }
    }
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

/// One bay of the proof sheet.
struct Exhibit {
    title: &'static str,
    law: &'static str,
    spin: Spin,
    runner: Runner,
    value: usize,
    /// Whether the bay captions its parts as an anatomy plate.
    annotated: bool,
}

impl Exhibit {
    fn new(title: &'static str, law: &'static str, spin: Spin, value: usize) -> Self {
        Self {
            title,
            law,
            spin,
            runner: Runner::default(),
            value,
            annotated: false,
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface, fitted: bool, locked: bool) {
        swatch_bay(ui, self.title, self.law, |ui| {
            let strip = |ui: &mut egui::Ui| {
                let size = egui::vec2(ui.available_width(), 20.0);
                ui.allocate_exact_size(size, Sense::hover()).0
            };
            let fore = self.annotated.then(|| strip(ui));
            let landmarks = self.runner.show(
                ui,
                water,
                self.title,
                &self.spin,
                &mut self.value,
                fitted,
                locked,
            );
            if let Some(fore) = fore {
                let aft = strip(ui);
                caption(ui, [fore, aft], landmarks);
            }
            ui.add_space(6.0);
            let chosen = if self.spin.siding && self.value == 0 {
                "none"
            } else {
                self.spin
                    .options
                    .get(self.value)
                    .map_or("", |option| option.line)
            };
            let _ = ui.label(
                TypeRole::Label
                    .text(format!("VALUE · {chosen}"))
                    .color(chrome::HOT),
            );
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

/// The runner proof sheet.
pub struct RunnersTab {
    /// Whether the trench covers are screwed down.
    fitted: bool,
    locked: bool,
    anatomy: Exhibit,
    rail: [Exhibit; 3],
    ladder: Exhibit,
    siding: Exhibit,
}

impl Default for RunnersTab {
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
            anatomy: Exhibit {
                annotated: true,
                ..Exhibit::new(
                    "00 · ANATOMY AT TWICE SIZE",
                    "sapphire crystal in a bronze bezel on blued ways · ball detent on a notched comb · pinion truck on a rack · coil-sprung buffers",
                    Spin {
                        options: &PHENOTYPE,
                        scale: 2.0,
                        ..spin
                    },
                    1,
                )
            },
            rail: [
                Exhibit::new(
                    "01 · RACK RUNNER",
                    "black recess, light ink · pinion truck hauls through two centring springs · coil-sprung buffers",
                    spin,
                    2,
                ),
                Exhibit::new(
                    "02 · DIAL CORD RUNNER",
                    "lamp carriage under a stencil · cord over capstan and idler, sprung at the clamp · rubber bumpers",
                    Spin {
                        options: &FIELDS,
                        bed: Bed::Lamplit,
                        drive: Drive::Cord,
                        arrest: Arrest::Rubber,
                        ..spin
                    },
                    1,
                ),
                Exhibit::new(
                    "03 · SLIDE RULE",
                    "bone scale, soot ink, two-line engraving · dial cord · water dashpots that vent a jet and creep back",
                    Spin {
                        options: &SUBSTANCES,
                        bed: Bed::Bone,
                        drive: Drive::Cord,
                        arrest: Arrest::Dashpot,
                        ..spin
                    },
                    0,
                ),
            ],
            ladder: Exhibit::new(
                "04 · LADDER",
                "engravings too long to stand abreast stack down a vertical rail; type is never squeezed · rack drive",
                Spin {
                    options: &HORMONES,
                    ladder: true,
                    ..spin
                },
                0,
            ),
            siding: Exhibit::new(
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
        }
    }
}

impl RunnersTab {
    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        tab_heading(
            ui,
            "RUNNERS · ONE OF N ON A SLIDE-RULE RAIL",
            "click an engraving, drag the runner, or focus and use the arrow keys · the value changes at once and the carriage follows with its own inertia · flip WET/DRY to change the crystal's bend and the ring-down",
        );
        let _ = ui.horizontal(|ui| {
            let _ = ui.label(chrome::eyebrow("TRENCH COVERS"));
            let _ = compact_bat_toggle(
                ui,
                water,
                "runner-covers",
                &mut self.fitted,
                "FITTED",
                "LIFTED",
                false,
            );
            ui.add_space(28.0);
            let _ = ui.label(chrome::eyebrow("LOCKOUT GRILLE"));
            let _ = compact_bat_toggle(
                ui,
                water,
                "runner-lockout",
                &mut self.locked,
                "LOCKED",
                "FREE",
                true,
            );
        });
        ui.add_space(10.0);
        self.anatomy.show(ui, water, self.fitted, false);
        ui.add_space(10.0);
        ui.columns(2, |columns| {
            for exhibit in &mut self.rail {
                exhibit.show(&mut columns[0], water, self.fitted, false);
                columns[0].add_space(10.0);
            }
            self.ladder.show(&mut columns[1], water, self.fitted, false);
            columns[1].add_space(10.0);
            self.siding
                .show(&mut columns[1], water, self.fitted, self.locked);
        });
    }
}
