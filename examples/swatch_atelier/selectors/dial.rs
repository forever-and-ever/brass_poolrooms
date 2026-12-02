//! Dials: one-of-n selection as a rotary switch seen from above. A bronze
//! knob, its rim fluted for the fingers and its face crowned, carries a
//! triangular nose. Its axle passes through a hole no wider than itself, so
//! nothing shows behind the knob but the panel. Round it stand stamped metal
//! plaques, one to a station, each with its nearest corner drawn out to a
//! point where the nose would meet it. The plaques are the vocabulary, each
//! at its full length and at equal weight; the nose is the choice.

use std::f32::consts::{PI, TAU};

use brass_foundry::{Model, Vec3, Vertex};
use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, Key, Pos2, Rect, Sense, Vec2, vec2},
    water::{Poke, Surface, Wetness},
};

use super::{
    HAMMER, HAMMER_PACE, Landmark,
    motion::{Carriage, PACE, Stop, Track},
};
use crate::swatch_atelier::{
    forge::{ForgeBatch, frame_dt, paint_engraved_text, refusal_ping, sphere_dome, swirl_wake},
    lockout::{self, Edge, Grille},
    materials::{finish, ink},
};

/// The most stations one dial carries; a longer choice belongs on a ladder.
const STATIONS: usize = 6;
/// Angle between neighbouring stations.
const PITCH: f32 = PI / 3.6;
/// Design points of the shared equation of motion per radian of knob: the
/// detent's notch, the hitch's lag and the drive's pace all turn by it.
const ARC: f32 = 40.0;
/// Daylight between a nose resting on an end station and its stop.
const CLEAR: f32 = 0.75;
/// Knob angle gathered before one wake is sent to the water.
const SWIRL: f32 = 0.1;

/// Radii from the spindle: the dead centre inside which a hand's bearing is
/// too coarse to read, the knob's lobes, the nose's root and tip, the frame
/// of the Lockout Grille, where a plaque's point ends, and where the corner
/// it is drawn from stands.
const HUB: f32 = 4.4;
const KNOB: f32 = 16.0;
const NOSE: [f32; 2] = [12.0, 27.4];
const GUARD: f32 = 29.2;
const POINT: f32 = 31.0;
const BERTH: f32 = 38.0;
/// Half-width of the nose at its root, which the knob hides, and the chamfer
/// of its flanks.
const FLANK: f32 = 6.0;
const RIDGE: f32 = 0.8;
/// The flutes round the knob's rim, and how deep each is scalloped.
const FLUTES: f32 = 12.0;
const FLUTE: f32 = 1.6;
/// Radius of the knob's crowned face, in widths of the knob, and the plan
/// width and the fall of the chamfer that breaks its rim.
const CROWNING: f32 = 8.0;
const BREAK: [f32; 2] = [1.5, 2.0];
/// Heights above the panel: the nose's foot, which is the knob's too, and
/// its face; the knob's crown; and a plaque.
const RISE: [f32; 2] = [0.5, 3.4];
const CROWN: f32 = 8.0;
const PLAQUE: f32 = 1.5;
/// A plaque: the room it leaves round its legend, how far in from each end
/// its rivets stand, how far along each edge its point is drawn from, the
/// width of its chamfer, and the gap it keeps from a neighbour.
const ROOM: Vec2 = vec2(9.8, 3.6);
const RIVET: f32 = 3.2;
const SPUR: f32 = 5.5;
const BEVEL: f32 = 0.8;
const GAP: f32 = 3.0;
/// Fall of the lowest cast shadow.
const SHADE: f32 = 2.0;
/// The lean beneath which a bearing counts as square to an axis.
const SQUARE: f32 = 1e-3;

const UP: Vec3 = Vec3::new(0.0, 0.0, 1.0);

/// The plan point at `radius` on `bearing`, raised to `height`. Bearings run
/// clockwise from straight up.
fn polar(radius: f32, bearing: f32, height: f32) -> Vec3 {
    let (sine, cosine) = bearing.sin_cos();
    Vec3::new(radius * sine, -radius * cosine, height)
}

/// Plan corners of a part swung to `bearing`, each given as its distance out
/// from the spindle and abeam of the bearing.
fn swung<const N: usize>(bearing: f32, corners: [[f32; 2]; N]) -> [[f32; 2]; N] {
    let (sine, cosine) = bearing.sin_cos();
    corners.map(|[out, abeam]| [out * sine + abeam * cosine, abeam * sine - out * cosine])
}

/// What a dial is asked to be.
#[derive(Clone, Copy)]
pub struct Rose {
    /// What each plaque says, clockwise.
    options: &'static [&'static str],
    scale: f32,
}

impl Rose {
    /// A dial of `options`, clockwise, at `scale`.
    ///
    /// # Panics
    ///
    /// Panics when asked to carry more than [`STATIONS`] options.
    pub const fn new(options: &'static [&'static str], scale: f32) -> Self {
        assert!(
            options.len() <= STATIONS,
            "a dial carries at most six stations"
        );
        Self { options, scale }
    }

    /// The option at `index`.
    pub fn option(&self, index: usize) -> &'static str {
        self.options.get(index).copied().unwrap_or("")
    }

    /// Whether the dial is drawn large enough to caption as an anatomy plate.
    pub fn magnified(&self) -> bool {
        self.scale > 1.0
    }

    /// Bearing of every station, fanned about straight up.
    fn bearings(&self) -> Vec<f32> {
        let count = self.options.len();
        (0..count)
            .map(|index| (index as f32 - (count as f32 - 1.0) * 0.5) * PITCH)
            .collect()
    }
}

/// One option's plaque, in design points.
struct Plaque {
    /// Centre of its rectangle, from the spindle.
    centre: Vec2,
    half: Vec2,
    /// Its outline about that centre: the rectangle, with the corner nearest
    /// the spindle drawn out to a point.
    outline: Vec<[f32; 2]>,
}

impl Plaque {
    /// A level plaque of half-size `half` on `bearing`. The point of its
    /// rectangle nearest the spindle stands on the bearing at `range`: a
    /// corner, or the middle of an edge when the bearing runs square to it.
    /// From there the metal is drawn out along the bearing to a point just
    /// clear of the nose's sweep, where the nose would meet it.
    fn berthed(bearing: f32, half: Vec2, range: f32) -> Self {
        let (sine, cosine) = bearing.sin_cos();
        let stand = |lean: f32| {
            if lean.abs() < SQUARE {
                0.0
            } else {
                lean.signum()
            }
        };
        let away = vec2(stand(sine) * half.x, stand(-cosine) * half.y);
        let nearest = -away;
        let tip = nearest + vec2(-sine, cosine) * (range - POINT);
        let corners = [
            vec2(-half.x, -half.y),
            vec2(half.x, -half.y),
            vec2(half.x, half.y),
            vec2(-half.x, half.y),
        ];
        let drawn = |from: Vec2, toward: Vec2| from + (toward - from).normalized() * SPUR;
        let mut outline = Vec::with_capacity(7);
        for (index, corner) in corners.into_iter().enumerate() {
            let [last, next] = [corners[(index + 3) % 4], corners[(index + 1) % 4]];
            if (corner - nearest).length() < SQUARE {
                outline.extend([drawn(corner, last), tip, drawn(corner, next)]);
                continue;
            }
            outline.push(corner);
            if ((corner + next) * 0.5 - nearest).length() < SQUARE {
                outline.extend([drawn(nearest, corner), tip, drawn(nearest, next)]);
            }
        }
        Self {
            centre: vec2(sine, -cosine) * range + away,
            half,
            outline: outline
                .into_iter()
                .map(|point| [point.x, point.y])
                .collect(),
        }
    }

    /// Every plaque of a dial. Each stands off the spindle by the same
    /// range, but one straight above it is centred on its bearing, and so
    /// stands off far enough to clear whichever neighbours it overhangs.
    fn berths(bearings: &[f32], halves: &[Vec2]) -> Vec<Self> {
        let mut plaques = bearings
            .iter()
            .zip(halves)
            .map(|(bearing, half)| Self::berthed(*bearing, *half, BERTH))
            .collect::<Vec<_>>();
        for (index, (bearing, half)) in bearings.iter().zip(halves).enumerate() {
            if bearing.sin().abs() >= SQUARE {
                continue;
            }
            let own = plaques[index].rect();
            let range = plaques
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, other)| other.rect())
                .filter(|other| other.left() < own.right() && own.left() < other.right())
                .fold(BERTH, |range, other| range.max(GAP - other.top()));
            plaques[index] = Self::berthed(*bearing, *half, range);
        }
        plaques
    }

    fn rect(&self) -> Rect {
        Rect::from_center_size(self.centre.to_pos2(), self.half * 2.0)
    }

    /// The rectangle grown to take in its point.
    fn reach(&self) -> Rect {
        let mut reach = self.rect();
        for [x, y] in &self.outline {
            reach.extend_with((self.centre + vec2(*x, *y)).to_pos2());
        }
        reach
    }

    /// The plaque as one die about its centre.
    fn die(&self) -> Model {
        die(&self.outline, Vec2::ZERO, [0.0, PLAQUE], BEVEL)
    }
}

/// A plate over `outline`, which is star-shaped about `hub` and may run
/// either way round: chamfered along every edge from its foot up to a face
/// inset by `bevel`.
fn die(outline: &[[f32; 2]], hub: Vec2, [foot, brow]: [f32; 2], bevel: f32) -> Model {
    let count = outline.len();
    let at = |index: usize| {
        let [x, y] = outline[index % count];
        vec2(x, y)
    };
    // Each edge's normal must point into the metal, whichever way the
    // outline runs.
    let area: f32 = (0..count)
        .map(|index| at(index).x * at(index + 1).y - at(index + 1).x * at(index).y)
        .sum();
    let inward = |index: usize| {
        let edge = (at(index + 1) - at(index)).normalized();
        vec2(-edge.y, edge.x) * area.signum()
    };
    let inset = |index: usize| {
        let [before, after] = [inward(index + count - 1), inward(index)];
        at(index) + (before + after) * (bevel / (1.0 + before.dot(after)))
    };
    let face = |point: Vec2| Vertex::new(Vec3::new(point.x, point.y, brow), UP);
    let mut model = Model::default();
    for index in 0..count {
        let [low, high] = [[at(index), at(index + 1)], [inset(index), inset(index + 1)]];
        model.triangle(face(hub), face(high[0]), face(high[1]));
        let outward = -inward(index);
        let climb = brow - foot;
        let lean = Vec3::new(outward.x * climb, outward.y * climb, bevel).normalized();
        model.quad([
            Vertex::new(Vec3::new(low[0].x, low[0].y, foot), lean),
            Vertex::new(Vec3::new(low[1].x, low[1].y, foot), lean),
            Vertex::new(Vec3::new(high[1].x, high[1].y, brow), lean),
            Vertex::new(Vec3::new(high[0].x, high[0].y, brow), lean),
        ]);
    }
    model
}

/// A hand on the knob: the place it hauls the nose toward, and the bearing it
/// was last seen at.
struct Grip {
    haul: f32,
    bearing: Option<f32>,
}

/// A dial's whole moving state.
#[derive(Default)]
pub struct Dial {
    carriage: Option<Carriage>,
    grip: Option<Grip>,
    /// Travel not yet surrendered to the water.
    swept: f32,
}

impl Dial {
    /// Lay out, drive, and paint one dial, and report where its parts stand.
    /// `value` indexes the rose's options and changes the instant the hand
    /// decides, never when the nose arrives.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        water: &mut Surface,
        id: impl egui::AsIdSalt,
        rose: &Rose,
        value: &mut usize,
        locked: bool,
    ) -> Vec<Landmark> {
        let scale = rose.scale;
        let mut font = TypeRole::Label.monospace(ui.style());
        font.size *= scale;
        let bearings = rose.bearings();
        *value = (*value).min(bearings.len().saturating_sub(1));
        let halves = rose
            .options
            .iter()
            .map(|option| {
                let legend =
                    ui.painter()
                        .layout_no_wrap((*option).to_owned(), font.clone(), ink::STAMP);
                legend.size() * 0.5 / scale + ROOM
            })
            .collect::<Vec<_>>();
        let plaques = Plaque::berths(&bearings, &halves);

        // The mechanism allocates its whole painted envelope, cast shadow included.
        let mut bounds = Rect::from_center_size(Pos2::ZERO, Vec2::splat(2.0 * POINT));
        for plaque in &plaques {
            bounds = bounds.union(plaque.reach());
        }
        bounds.max.y += SHADE;
        let (envelope, _) = ui.allocate_exact_size(bounds.size() * scale, Sense::hover());
        let spindle = envelope.min - bounds.min.to_vec2() * scale;
        let stand = |rect: Rect| {
            Rect::from_min_max(
                spindle + rect.min.to_vec2() * scale,
                spindle + rect.max.to_vec2() * scale,
            )
        };
        let id = ui.make_persistent_id(id);
        let face = Rect::from_center_size(spindle, Vec2::splat(2.0 * GUARD * scale));
        let response = ui.interact(face, id, Sense::click_and_drag());
        let mut struck = None;
        for (index, plaque) in plaques.iter().enumerate() {
            let plate = ui.interact(stand(plaque.rect()), id.with(index), Sense::click());
            if plate.clicked() {
                struck = Some(index);
            }
        }

        let stations = bearings
            .iter()
            .map(|bearing| bearing * ARC)
            .collect::<Vec<_>>();
        let station = |index: usize| stations.get(index).copied().unwrap_or(0.0);
        let track = Track {
            stations: &stations,
            reach: [
                station(0) - CLEAR,
                station(stations.len().saturating_sub(1)) + CLEAR,
            ],
            stop: Stop::BUFFER,
            wet: water.wetness() != Wetness::Dry,
        };
        let mut carriage = self
            .carriage
            .unwrap_or_else(|| Carriage::parked(station(*value)));

        let pointer = response
            .interact_pointer_pos()
            .map(|pos| (pos - spindle) / scale)
            .filter(|offset| offset.length() > HUB)
            .map(|offset| offset.x.atan2(-offset.y));
        if locked {
            self.grip = None;
            if struck.is_some() || response.clicked() || response.drag_started() {
                refusal_ping(water, face);
            }
        } else {
            self.steer(
                ui,
                &response,
                pointer,
                struck,
                carriage.place,
                &track,
                value,
            );
        }
        let hand = self.grip.as_ref().map(|grip| grip.haul);
        let motion = carriage.advance(frame_dt(ui.ctx()), &track, station(*value), hand);
        self.carriage = Some(carriage);
        if motion.live {
            ui.ctx().request_repaint();
        }

        let works = Works {
            carriage,
            gripped: response.hovered() || response.dragged(),
            locked,
        };
        let spot = |point: Vec3| spindle + vec2(point.x, point.y) * scale;

        // The flutes shear the water round the knob; a nose brought up
        // against a stop hammers what it was pushing.
        self.swept += motion.travel / ARC;
        if self.swept.abs() >= SWIRL {
            swirl_wake(water, spindle, KNOB * scale, self.swept);
            self.swept = 0.0;
        }
        let struck = motion.struck[0].max(motion.struck[1]);
        if struck > HAMMER_PACE {
            water.poke(
                Rect::from_center_size(spot(works.tip()), Vec2::splat(8.0 * scale)),
                Poke::ring(HAMMER * struck / PACE),
            );
        }

        let mut landmarks = works.landmarks(&spot);
        if let Some(plaque) = plaques.first() {
            landmarks.push(Landmark {
                name: "PLAQUE",
                at: spindle + (plaque.centre + vec2(0.0, plaque.half.y)) * scale,
                fore: false,
            });
        }
        if ui.is_rect_visible(envelope) {
            let painter = ui.painter();
            for (plaque, option) in plaques.iter().zip(rose.options) {
                let at = spindle + plaque.centre * scale;
                let die = plaque.die();
                let mut batch = ForgeBatch::with_scale(at, scale);
                batch.shadow(&die, 0.0, 140);
                batch.forge(&die, finish::MACHINED);
                for end in [-1.0, 1.0] {
                    batch.forge(
                        &sphere_dome(
                            end * (plaque.half.x - RIVET),
                            0.0,
                            PLAQUE,
                            1.1,
                            1.1,
                            0.7,
                            4,
                            8,
                            true,
                        ),
                        finish::DARK,
                    );
                }
                batch.paint(painter);
                paint_engraved_text(
                    painter,
                    at,
                    *option,
                    font.clone(),
                    ink::STAMP,
                    ink::STAMP_LIP,
                );
            }
            let mut batch = ForgeBatch::with_scale(spindle, scale);
            works.forge(&mut batch);
            batch.paint(painter);
        }
        landmarks
    }

    /// Read the hand. A press grips the knob wherever it was taken and turns
    /// it through the angle the hand then sweeps; release commits the station
    /// the nose then stands nearest, whatever momentum it carries. A click on
    /// the face, a struck plaque, or a key commits at once.
    fn steer(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        pointer: Option<f32>,
        struck: Option<usize>,
        place: f32,
        track: &Track<'_>,
        value: &mut usize,
    ) {
        if response.drag_started() {
            self.grip = Some(Grip {
                haul: place,
                bearing: pointer,
            });
        }
        if let Some(grip) = &mut self.grip
            && let Some(bearing) = pointer
        {
            if let Some(last) = grip.bearing {
                let swept = (bearing - last + PI).rem_euclid(TAU) - PI;
                grip.haul = (grip.haul + swept * ARC).clamp(
                    track.reach[0] - track.stop.stroke,
                    track.reach[1] + track.stop.stroke,
                );
            }
            grip.bearing = Some(bearing);
        }
        if response.drag_stopped() && self.grip.take().is_some() {
            *value = track.nearest(place);
        } else if response.clicked()
            && let Some(bearing) = pointer
        {
            *value = track.nearest(bearing * ARC);
        }
        if let Some(index) = struck {
            *value = index;
        }
        if struck.is_some() || response.clicked() {
            response.request_focus();
        }
        if response.has_focus() {
            // Every arrow steps the choice; none may also walk the focus off
            // the dial.
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..egui::EventFilter::default()
                    },
                );
            });
            let last = track.stations.len().saturating_sub(1);
            ui.input(|input| {
                if input.key_pressed(Key::ArrowLeft) || input.key_pressed(Key::ArrowDown) {
                    *value = value.saturating_sub(1);
                }
                if input.key_pressed(Key::ArrowRight) || input.key_pressed(Key::ArrowUp) {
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
}

/// One frame of a dial, ready to forge.
struct Works {
    carriage: Carriage,
    gripped: bool,
    locked: bool,
}

impl Works {
    fn angle(&self) -> f32 {
        self.carriage.place / ARC
    }

    /// Where the nose's tip stands.
    fn tip(&self) -> Vec3 {
        polar(NOSE[1], self.angle(), RISE[1])
    }

    /// Every named part, for an anatomy plate.
    fn landmarks(&self, spot: &impl Fn(Vec3) -> Pos2) -> Vec<Landmark> {
        let angle = self.angle();
        let spindle = spot(Vec3::ZERO);
        [
            ("KNOB", polar(KNOB - 5.0, angle + 1.1, CROWN)),
            ("NOSE", polar(f32::midpoint(KNOB, NOSE[1]), angle, RISE[1])),
            (
                "FLUTE",
                polar(KNOB - 0.5 * FLUTE, angle - 2.5 * TAU / FLUTES, CROWN),
            ),
        ]
        .into_iter()
        .map(|(name, point)| {
            let at = spot(point);
            Landmark {
                name,
                at,
                fore: at.y < spindle.y,
            }
        })
        .collect()
    }

    /// Forge the dial from the panel up.
    fn forge(&self, batch: &mut ForgeBatch) {
        // The nose rides just clear of the panel. The detent that holds it
        // at a station and the hitch the knob is hauled through lie beneath
        // the crown, and the axle's hole beneath them: all out of sight.
        let angle = self.angle();
        let middle = polar(f32::midpoint(NOSE[0], NOSE[1]), angle, 0.0);
        let nose = die(
            &swung(angle, [[NOSE[0], -FLANK], [NOSE[1], 0.0], [NOSE[0], FLANK]]),
            vec2(middle.x, middle.y),
            RISE,
            RIDGE,
        );
        let knob = knob(angle);
        // Darkened bronze leaves the crown of the knob room to show in the
        // light; the nose is bare, the brightest thing on the dial.
        let [body, pointer] = if self.gripped {
            [finish::DARK_GRIPPED, finish::GRIPPED]
        } else {
            [finish::DARK, finish::MACHINED]
        };
        // The Lockout Grille is the plunger's mesh, pillowed over the knob and
        // the whole sweep of its nose. Its frame sits on the panel.
        let grille = self.locked.then(|| {
            Grille::over(Edge::round(GUARD), |x, y| {
                let radius = x.hypot(y);
                if radius <= KNOB {
                    CROWN
                } else if radius <= NOSE[1] {
                    RISE[1]
                } else {
                    0.0
                }
            })
            .die(0.0)
        });
        if let Some(grille) = &grille {
            batch.shadow(grille, 0.0, lockout::SHADE);
        }
        batch.shadow(&nose, 0.0, 120);
        batch.shadow(&knob, 0.0, 150);
        batch.forge(&nose, pointer);
        batch.forge(&knob, body);
        if let Some(grille) = &grille {
            batch.forge(grille, finish::MACHINED);
        }
    }
}

/// The knob, turned to `angle`: a disc whose rim is scalloped into flutes, a
/// lobe standing over the nose, whose face is crowned to a sphere `CROWNING`
/// times its width in radius, and whose rim is broken by a chamfer.
fn knob(angle: f32) -> Model {
    const SPOKES: usize = 144;
    const RINGS: usize = 6;
    let globe = CROWNING * 2.0 * KNOB;
    let [run, fall] = BREAK;
    let rim = |bearing: f32| KNOB - FLUTE * (0.5 - 0.5 * (FLUTES * (bearing - angle)).cos());
    // The way out through the rim, in plan.
    let out = |bearing: f32| {
        let swell = -0.5 * FLUTE * FLUTES * (FLUTES * (bearing - angle)).sin();
        let (sine, cosine) = bearing.sin_cos();
        let radius = rim(bearing);
        Vec3::new(
            radius * sine - swell * cosine,
            -radius * cosine - swell * sine,
            0.0,
        )
        .normalized()
    };
    let crowned = |radius: f32, bearing: f32| {
        let lean = radius / globe;
        let upright = (1.0 - lean * lean).sqrt();
        let outward = polar(lean, bearing, 0.0);
        Vertex::new(
            polar(radius, bearing, CROWN - globe * (1.0 - upright)),
            Vec3::new(outward.x, outward.y, upright),
        )
    };
    let lip = |bearing: f32| crowned(rim(bearing) - run, bearing).position.z;
    let broken = |radius: f32, height: f32, bearing: f32| {
        Vertex::new(
            polar(radius, bearing, height),
            (out(bearing) * fall + UP * run).normalized(),
        )
    };
    // The upright wall is never seen, but it throws its share of the shadow.
    let wall =
        |height: f32, bearing: f32| Vertex::new(polar(rim(bearing), bearing, height), out(bearing));
    let mut model = Model::default();
    for spoke in 0..SPOKES {
        let [from, to] = [spoke, spoke + 1].map(|spoke| TAU * spoke as f32 / SPOKES as f32);
        for ring in 0..RINGS {
            let reach =
                |ring: usize, bearing: f32| (rim(bearing) - run) * ring as f32 / RINGS as f32;
            model.quad([
                crowned(reach(ring, from), from),
                crowned(reach(ring + 1, from), from),
                crowned(reach(ring + 1, to), to),
                crowned(reach(ring, to), to),
            ]);
        }
        model.quad([
            broken(rim(from) - run, lip(from), from),
            broken(rim(from), lip(from) - fall, from),
            broken(rim(to), lip(to) - fall, to),
            broken(rim(to) - run, lip(to), to),
        ]);
        model.quad([
            wall(lip(from) - fall, from),
            wall(RISE[0], from),
            wall(RISE[0], to),
            wall(lip(to) - fall, to),
        ]);
    }
    model
}
