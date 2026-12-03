//! What the hand takes to turn a figure wheel. The wheel and its window are
//! one; the tender is over this part.
//!
//! - The rim: a knurled wheel pinned on the figure wheel's own axle, a
//!   little larger than it, so that its crown stands through a slot of its
//!   own beside the window. The thumb rolls it, and the figures go with it.
//! - The lever: the toggle's shaft and yoke, sprung to stand straight out
//!   of its aperture. Thrown up or down it clutches the wheel to a running
//!   shaft, and the harder it is thrown the faster the wheel runs.
//! - The keys: two plungers, one above the other. Each drives a pawl: one
//!   stroke takes the wheel on one line.
//! - The glass: nothing. The crystal fills the casing, and the wheel is
//!   turned through it.

use std::f32::consts::{PI, TAU};

use brass_foundry::{Model, Vec3, Vertex};
use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, CursorIcon, Id, Rect, Response, Sense},
    water::{Poke, Surface},
};

use super::wheel::{AXLE, RADIUS};
use crate::swatch_atelier::{
    forge::{
        ForgeBatch, Liner, Spring1D, beveled_slab, cylinder_segment, paint_engraved_text, rod,
    },
    materials::{finish, ink},
    selectors::motion::Motion,
};

/// How far the rim's crown stands proud of the faceplate, and so its radius.
const PROUD: f32 = 2.2;
const RIM: f32 = AXLE + PROUD;
/// Half-size of the rim's slot, and the play the rim has across it.
const SLOT: [f32; 2] = [3.6, 14.0];
const PLAY: f32 = 0.5;
/// The flutes filed across the rim: the angle from one to the next, and
/// their depth. Each is a narrow cut, and leaves most of the tread standing
/// between it and the next.
const FLUTE: [f32; 2] = [0.22, 0.8];
/// The plan width and the fall of the chamfer that breaks each edge of the
/// rim.
const BREAK: [f32; 2] = [0.9, 0.7];
/// The depth beneath the faceplate at which the rim has lost the light.
const RIM_FATHOM: f32 = 3.5;
/// Rim travel, in screen points, gathered before one wake is sent to the
/// water, and the water's answer to a point of it.
const WAKE: f32 = 2.0;
const SHEAR: f32 = 0.05;

/// The lever, as the toggle's: the depth of its pivot, the depth no light
/// reaches, the radius of its shaft, and the play the shaft has in its
/// aperture.
const PIVOT: f32 = 4.0;
const FATHOM: f32 = 3.0;
const SHAFT: f32 = 1.7;
/// How far the lever is thrown either way, the length of its shaft, and the
/// half-length and the radius of its yoke.
const SWEEP: f32 = 0.62;
const REACH: f32 = 13.0;
const YOKE: [f32; 2] = [5.0, 2.6];
/// Half the width of faceplate the yoke sweeps over.
const SWEPT: f32 = YOKE[0] + 1.2;
/// The share of its throw through which the lever only takes up slack, the
/// throw a point of the hand's travel gives it, and the lines a second the
/// wheel runs at when the clutch first bites and when it is thrown home.
const SLACK: f32 = 0.3;
const THROW: f32 = 0.11;
const RUN: [f32; 2] = [2.5, 70.0];
/// The pace a struck lever nods at.
const NOD: f32 = 20.0;

/// A key: its half-size, the half-size of the aperture it plays in, how far
/// its crown stands proud at rest, its stroke, and how far each key stands
/// from the axle's line.
const KEY: [f32; 2] = [4.6, 5.0];
const KEYWAY: [f32; 2] = [KEY[0] + PLAY, KEY[1] + PLAY];
const RISE: f32 = 1.6;
const STROKE: f32 = 2.0;
const BERTH: f32 = 7.1;
/// The pace a struck key dips at.
const DIP: f32 = 110.0;

/// What the hand did this frame.
#[derive(Default)]
pub struct Deed {
    /// Lines it sent the wheel on.
    pub lines: i32,
    /// The place it hauls the wheel's face toward.
    pub haul: Option<f32>,
    /// Whether it is on the part.
    pub held: bool,
}

/// The part the hand takes, and where it stands.
pub enum Hand {
    /// Where the rim was gripped, and the travel not yet surrendered to the
    /// water.
    Rim { grip: Option<f32>, swept: f32 },
    /// The lever's throw, upward, and the share of a line the clutch has
    /// run the wheel on.
    Lever { tilt: Spring1D, feed: f32 },
    /// The stroke of the upper and of the lower key.
    Keys { stroke: [Spring1D; 2] },
    /// Where the wheel was gripped through its crystal.
    Glass { grip: Option<f32> },
}

/// A frame of reference on the screen: design points about `origin`,
/// magnified by `scale`.
#[derive(Clone, Copy)]
pub struct Stand {
    pub origin: egui::Pos2,
    pub scale: f32,
}

impl Stand {
    /// The same, with its origin moved by `by`.
    pub fn moved(self, by: [f32; 2]) -> Self {
        Self {
            origin: self.origin + egui::vec2(by[0], by[1]) * self.scale,
            ..self
        }
    }

    pub fn rect(self, half: [f32; 2]) -> Rect {
        Rect::from_center_size(self.origin, egui::vec2(half[0], half[1]) * 2.0 * self.scale)
    }

    pub fn batch(self) -> ForgeBatch {
        ForgeBatch::with_scale(self.origin, self.scale)
    }
}

/// A hand on something that turns with the wheel, `gear` times as fast as
/// its face: the place it hauls the face toward.
fn haul(
    response: &Response,
    grip: &mut Option<f32>,
    place: f32,
    gear: f32,
    scale: f32,
) -> Option<f32> {
    let along = |pointer: egui::Pos2| pointer.y / (scale * gear);
    if response.drag_started() {
        // A drag is known only once the hand has moved: the grip is where
        // it first pressed.
        *grip = response
            .ctx
            .input(|input| input.pointer.press_origin())
            .map(|origin| place + along(origin));
    } else if !response.dragged() {
        *grip = None;
    }
    grip.zip(response.interact_pointer_pos())
        .map(|(grip, pointer)| grip - along(pointer))
}

/// Which way a click on `response` sends the wheel: on, from its upper
/// half.
fn struck(response: &Response) -> i32 {
    response
        .interact_pointer_pos()
        .filter(|_| response.clicked())
        .map_or(0, |pointer| {
            if pointer.y < response.rect.center().y {
                1
            } else {
                -1
            }
        })
}

impl Hand {
    pub const fn rim() -> Self {
        Self::Rim {
            grip: None,
            swept: 0.0,
        }
    }

    pub const fn lever() -> Self {
        Self::Lever {
            tilt: Spring1D::resting(0.0),
            feed: 0.0,
        }
    }

    pub const fn keys() -> Self {
        Self::Keys {
            stroke: [Spring1D::resting(0.0); 2],
        }
    }

    pub const fn glass() -> Self {
        Self::Glass { grip: None }
    }

    /// Half the width of faceplate the part stands in. None, for the glass,
    /// which needs no faceplate.
    pub fn column(&self) -> Option<f32> {
        match self {
            Self::Rim { .. } => Some(Liner::driven(SLOT).hole()[0]),
            Self::Lever { .. } => Some(SWEPT),
            Self::Keys { .. } => Some(Liner::driven(KEYWAY).hole()[0]),
            Self::Glass { .. } => None,
        }
    }

    /// The apertures it comes through: where the middle of each stands in
    /// its column, and the half-size each is clear.
    pub fn apertures(&self) -> Vec<(f32, [f32; 2])> {
        match self {
            Self::Rim { .. } => vec![(0.0, SLOT)],
            Self::Lever { .. } => vec![(
                0.0,
                [
                    SHAFT + PLAY,
                    PIVOT * SWEEP.tan() + SHAFT / SWEEP.cos() + PLAY,
                ],
            )],
            Self::Keys { .. } => [-BERTH, BERTH].map(|berth| (berth, KEYWAY)).into(),
            Self::Glass { .. } => Vec::new(),
        }
    }

    /// Read the hand on the part, which stands at `stand`. `pane` is the
    /// hand on the crystal, and `place` where the wheel's face presently
    /// stands.
    pub fn work(
        &mut self,
        ui: &egui::Ui,
        water: &mut Surface,
        id: Id,
        stand: Stand,
        pane: &Response,
        place: f32,
        dt: f32,
    ) -> Deed {
        let scale = stand.scale;
        match self {
            Self::Rim { grip, .. } => {
                let response = ui
                    .interact(
                        stand.rect(Liner::driven(SLOT).hole()),
                        id.with("rim"),
                        Sense::click_and_drag(),
                    )
                    .on_hover_cursor(CursorIcon::ResizeVertical);
                chrome::shallow_tension(ui, &response);
                Deed {
                    lines: struck(&response),
                    haul: haul(&response, grip, place, RIM / RADIUS, scale),
                    held: response.hovered() || response.dragged(),
                }
            }
            Self::Lever { tilt, feed } => {
                let rect = stand.rect([SWEPT, REACH * SWEEP.sin() + YOKE[1] + 1.0]);
                let response = ui
                    .interact(rect, id.with("lever"), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::ResizeVertical);
                chrome::shallow_tension(ui, &response);
                let mut lines = struck(&response);
                if response.dragged() {
                    let bite = |tilt: f32| ((tilt.abs() - SLACK) / (1.0 - SLACK)).max(0.0);
                    let was = bite(tilt.pos);
                    tilt.pos =
                        (tilt.pos - response.drag_delta().y / scale * THROW).clamp(-1.0, 1.0);
                    tilt.vel = 0.0;
                    let now = bite(tilt.pos);
                    let way = tilt.pos.signum();
                    if now == 0.0 {
                        *feed = 0.0;
                    } else if was == 0.0 {
                        // The clutch takes the wheel on a line as it bites.
                        *feed = way;
                        water.lever(rect, -way);
                    } else {
                        *feed += way * (RUN[0] + (RUN[1] - RUN[0]) * now * now) * dt;
                    }
                    lines = feed.trunc() as i32;
                    *feed -= lines as f32;
                    ui.ctx().request_repaint();
                } else {
                    *feed = 0.0;
                    tilt.vel += lines as f32 * NOD;
                    if tilt.step(dt, 34.0, 0.48) {
                        ui.ctx().request_repaint();
                    }
                }
                Deed {
                    lines,
                    haul: None,
                    held: response.hovered() || response.dragged(),
                }
            }
            Self::Keys { stroke } => {
                let hole = Liner::driven(KEYWAY).hole();
                let mut deed = Deed::default();
                for ((key, berth), way) in stroke.iter_mut().zip([-BERTH, BERTH]).zip([1, -1]) {
                    let rect = stand.moved([0.0, berth]).rect(hole);
                    let response = ui.interact(rect, id.with(("key", way)), Sense::drag());
                    chrome::shallow_tension(ui, &response);
                    if response.drag_started() {
                        deed.lines += way;
                        water.click(rect);
                    }
                    key.target = f32::from(u8::from(response.is_pointer_button_down_on()));
                    if key.step(dt, 70.0, 0.7) {
                        ui.ctx().request_repaint();
                    }
                    deed.held |= response.hovered() || response.dragged();
                }
                deed
            }
            Self::Glass { grip } => {
                if pane.hovered() || pane.dragged() {
                    ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
                }
                Deed {
                    lines: 0,
                    haul: haul(pane, grip, place, 1.0, scale),
                    held: pane.dragged(),
                }
            }
        }
    }

    /// Let go of the part: under a Lockout Grille no hand reaches it.
    pub fn rest(&mut self, ui: &egui::Ui, dt: f32) {
        let settling = match self {
            Self::Rim { grip, .. } | Self::Glass { grip } => {
                *grip = None;
                false
            }
            Self::Lever { tilt, feed } => {
                *feed = 0.0;
                tilt.step(dt, 34.0, 0.48)
            }
            Self::Keys { stroke } => stroke.iter_mut().fold(false, |settling, key| {
                key.target = 0.0;
                key.step(dt, 70.0, 0.7) || settling
            }),
        };
        if settling {
            ui.ctx().request_repaint();
        }
    }

    /// Show the wheel sent `lines` on by something other than the hand on
    /// the part: the lever nods the way of it, and the key of that way dips.
    pub fn nod(&mut self, lines: i32) {
        match self {
            Self::Lever { tilt, .. } => tilt.vel += lines.signum() as f32 * NOD,
            Self::Keys { stroke } => stroke[usize::from(lines < 0)].vel += DIP,
            Self::Rim { .. } | Self::Glass { .. } => {}
        }
    }

    /// Surrender the wheel's motion to the water. Only the rim is in it: the
    /// wheel turns behind its crystal.
    pub fn wake(&mut self, water: &mut Surface, stand: Stand, motion: Motion) {
        let Self::Rim { swept, .. } = self else {
            return;
        };
        *swept += motion.travel * RIM / RADIUS;
        if swept.abs() * stand.scale >= WAKE {
            water.poke(
                stand.rect(SLOT),
                Poke::drag(
                    (swept.abs() * stand.scale * SHEAR).min(1.0),
                    -swept.signum(),
                ),
            );
            *swept = 0.0;
        }
    }

    /// How high the part stands above the faceplate at a plan point of its
    /// column, wherever in its travel it was left.
    pub fn relief(&self, x: f32, y: f32) -> f32 {
        match self {
            Self::Rim { .. } if x.abs() <= SLOT[0] => (RIM * RIM - y * y).max(0.0).sqrt() - AXLE,
            Self::Lever { .. }
                if x.abs() <= YOKE[0] && y.abs() <= REACH * SWEEP.sin() + YOKE[1] =>
            {
                (REACH * REACH - y * y).max(0.0).sqrt() - PIVOT + YOKE[1]
            }
            Self::Keys { .. } if x.abs() <= KEY[0] && (y.abs() - BERTH).abs() <= KEY[1] => RISE,
            _ => 0.0,
        }
        .max(0.0)
    }

    /// Forge the part about the batch's origin. `turn` is the angle the
    /// figure wheel has turned through, upward at its crown.
    pub fn forge(&self, batch: &mut ForgeBatch, turn: f32, held: bool) {
        let metal = if held {
            finish::GRIPPED
        } else {
            finish::MACHINED
        };
        match self {
            Self::Rim { .. } => batch.sink(&rim(turn), metal, RIM_FATHOM),
            Self::Lever { tilt, .. } => {
                let angle = -tilt.pos.clamp(-1.0, 1.0) * SWEEP;
                let lean = |length: f32| {
                    Vec3::new(0.0, angle.sin() * length, angle.cos() * length - PIVOT)
                };
                let tip = lean(REACH);
                let shaft = rod(&[lean(0.0), lean(PIVOT / angle.cos()), tip], SHAFT, 12);
                let yoke = cylinder_segment(
                    Vec3::new(-YOKE[0], tip.y, tip.z),
                    Vec3::new(YOKE[0], tip.y, tip.z),
                    YOKE[1],
                    YOKE[1],
                    16,
                );
                batch.sink(&shaft, finish::MACHINED, FATHOM);
                batch.shadow(&yoke, 0.0, 110);
                batch.forge(&yoke, metal);
            }
            Self::Keys { stroke } => {
                for (key, berth) in stroke.iter().zip([-BERTH, BERTH]) {
                    let crown = RISE - STROKE * key.pos.clamp(0.0, 1.0);
                    let cap = beveled_slab(0.0, berth, KEY[0], KEY[1], -FATHOM, crown, 0.9);
                    batch.shadow(&cap, 0.0, 120);
                    batch.sink(&cap, metal, FATHOM);
                }
            }
            Self::Glass { .. } => {}
        }
    }

    /// Stamp what the part carries: each key, the way it sends the wheel.
    pub fn mark(&self, ui: &egui::Ui, stand: Stand) {
        if let Self::Keys { .. } = self {
            let mut font = TypeRole::Label.monospace(ui.style());
            font.size *= stand.scale;
            for (berth, way) in [(-BERTH, "+"), (BERTH, "−")] {
                paint_engraved_text(
                    ui.painter(),
                    stand.moved([0.0, berth]).origin,
                    way,
                    font.clone(),
                    ink::STAMP,
                    ink::STAMP_LIP,
                );
            }
        }
    }
}

/// The rim as its slot shows it, turned `turn` upward at its crown: a wheel
/// turned from bar, flutes filed across its tread and both its edges broken
/// by a chamfer. It comes up out of the dark at the foot of its slot, stands
/// proud of the faceplate at its crown, and goes down into the dark again.
fn rim(turn: f32) -> Model {
    const STEPS: usize = 12;
    let [pitch, depth] = FLUTE;
    let [run, fall] = BREAK;
    let half = SLOT[0] - PLAY;
    // The rim's radius at `angle` below the crown, and the way out through
    // its tread there.
    let tread = |angle: f32| {
        let phase = TAU * (angle + turn) / pitch;
        let land = 0.5 - 0.5 * phase.cos();
        let radius = RIM - depth * land.powi(3);
        let swell = -depth * 3.0 * land * land * PI / pitch * phase.sin();
        let (sine, cosine) = angle.sin_cos();
        (
            radius,
            Vec3::new(
                0.0,
                radius * sine - swell * cosine,
                radius * cosine + swell * sine,
            )
            .normalized(),
        )
    };
    let skin = |x: f32, angle: f32, drop: f32, lean: f32| {
        let (radius, out) = tread(angle);
        let (sine, cosine) = angle.sin_cos();
        Vertex::new(
            Vec3::new(
                x,
                ((radius - drop) * sine).clamp(-SLOT[1], SLOT[1]),
                (radius - drop) * cosine - AXLE,
            ),
            (out * run + Vec3::new(lean, 0.0, 0.0) * fall).normalized(),
        )
    };
    let reach = (SLOT[1] / (RIM - depth)).min(1.0).asin();
    let steps = (2.0 * reach / pitch * STEPS as f32).ceil() as usize;
    let mut model = Model::default();
    for step in 0..steps {
        let [near, far] =
            [step, step + 1].map(|step| reach * (2.0 * step as f32 / steps as f32 - 1.0));
        for [
            (left, left_drop, left_lean),
            (right, right_drop, right_lean),
        ] in [
            [(-half, fall, -1.0), (run - half, 0.0, -1.0)],
            [(run - half, 0.0, 0.0), (half - run, 0.0, 0.0)],
            [(half - run, 0.0, 1.0), (half, fall, 1.0)],
        ] {
            model.quad([
                skin(left, near, left_drop, left_lean),
                skin(right, near, right_drop, right_lean),
                skin(right, far, right_drop, right_lean),
                skin(left, far, left_drop, left_lean),
            ]);
        }
    }
    model
}
