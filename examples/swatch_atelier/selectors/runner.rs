//! Runners: one-of-n selection as a slide-rule runner. A bronze-framed
//! sapphire window rides two ways over an engraved bed and frames the chosen
//! engraving. The frame is the selection; the crystal is its ornament.

mod assembly;
mod optics;
mod spin;
pub(super) mod works;

use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, FontId, Key, Sense},
    water::{Poke, Surface, Wetness},
};

pub use self::spin::{Arrest, Bed, Drive, Engraving, Spin};
use self::{
    assembly::{Inscription, Works},
    optics::{AIR, Crystal, SAPPHIRE, WATER},
    spin::{AREA_PER_IMPULSE, Gauge, IMPULSE_CEILING, REACH, SEAT, WAY},
    works::Bench,
};
use super::{
    HAMMER, HAMMER_PACE, Landmark,
    motion::{Carriage, Motion, PACE, Track},
};
use crate::swatch_atelier::{
    forge::{frame_dt, refusal_ping},
    lockout::MOUNT,
};

/// Travel, in screen points, gathered before one wake is sent to the water.
const WAKE_QUANTUM: f32 = 1.5;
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

        // The mechanism allocates its whole painted envelope: the bedplate,
        // and round it the room a Lockout Grille's feet stand in, which the
        // cast shadow falls inside.
        let [along, across] = [gauge.plate_along(), gauge.plate_across()]
            .map(|[low, high]| [low - MOUNT, high + MOUNT]);
        let (size, origin) = if spin.ladder {
            (
                egui::vec2(across[1] - across[0], along[1] - along[0]),
                egui::vec2(across[1], -along[0]),
            )
        } else {
            (
                egui::vec2(along[1] - along[0], across[1] - across[0]),
                egui::vec2(-along[0], -across[0]),
            )
        };
        let (envelope, _) = ui.allocate_exact_size(size * scale, Sense::hover());
        let bench = Bench::new(envelope.min + origin * scale, scale, spin.ladder);
        let hold = gauge.bed + WAY + 1.0;
        let reach = bench.rect([gauge.ends[0], -hold], [gauge.ends[1], hold]);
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
            // The arrows along the rail step the choice; they must not also
            // walk the focus off it.
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: !ladder,
                        vertical_arrows: ladder,
                        ..egui::EventFilter::default()
                    },
                );
            });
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
                    [place - outline[0], -outline[1]],
                    [place + outline[0], outline[1]],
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
                [gauge.ends[side] - outward * REACH, -4.0],
                [gauge.ends[side], 4.0],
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
