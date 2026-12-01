//! Dials: one-of-n selection as a rotary switch seen from above. A fluted
//! bronze knob swings its nose round a blued detent ring, and each station's
//! notch points through a pilot jewel at the plaque that names it. The
//! plaques are the vocabulary, each at its full length and at equal weight;
//! the nose and the one lit jewel are the choice.

use std::f32::consts::{PI, TAU};

use brass_foundry::{EYE_Z, Model, Vec3, Vertex};
use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, Color32, Key, Pos2, Rect, Sense, Vec2, vec2},
    water::{Poke, Surface, Wetness},
};

use super::{
    HAMMER, HAMMER_PACE, Landmark,
    motion::{Carriage, PACE, Stop, Track},
    runner::works::{coil, prism},
};
use crate::swatch_atelier::forge::{
    ForgeBatch, Material, beveled_slab, cylinder_segment, cylinder_z, floor_quad, fluted_knob,
    frame_dt, refusal_ping, sphere_dome, swirl_wake, torus_ring,
};

/// The most stations one dial carries; a longer choice belongs on a ladder.
const STATIONS: usize = 6;
/// Angle between neighbouring stations.
const PITCH: f32 = PI / 3.6;
/// Design points of the shared equation of motion per radian of knob: the
/// detent's notch, the hitch's lag and the drive's pace all turn by it.
const ARC: f32 = 40.0;
/// Daylight between a nose resting on an end station and its buffer.
const CLEAR: f32 = 0.75;
/// Knob angle gathered before one wake is sent to the water.
const SWIRL: f32 = 0.1;

/// Radii from the spindle: its cap, the knob's flute crests, the hitch
/// window's centre line, the nose's root and tip, the buffers' common axis,
/// the detent ring's lands and rim, the pilot jewels, the escutcheon's face,
/// and the circle every plaque keeps clear of.
const CAP: f32 = 4.4;
const KNOB: f32 = 16.0;
const HITCH: f32 = 10.4;
const NOSE: [f32; 2] = [14.2, 20.8];
const STOP: f32 = 18.9;
const LAND: f32 = 23.2;
const RING: f32 = 28.6;
const JEWEL: f32 = 32.0;
const FACE: f32 = 35.6;
const BERTH: f32 = 40.0;
/// Depth of a detent notch, and radius of the ball it seats.
const DEPTH: f32 = 2.0;
const BALL: f32 = 1.3;
/// A lit pilot jewel's glass, and the fraction of it an unlit one shows.
const LAMP: [f32; 3] = [255.0, 186.0, 104.0];
const UNLIT: f32 = 0.26;
/// Half-width of the nose at its root and at its tip.
const FLANK: [f32; 2] = [3.0, 1.6];
/// Half the angle the hitch window opens, and the angle one buffer's plunger
/// and spring take up.
const WINDOW: f32 = 0.7;
const BUFFER: f32 = 0.4;
/// Heights above the panel: the escutcheon's face, the ring, the buffers'
/// axis, the nose, the knob's crown, a plaque, and the lockout cage.
const FACE_TOP: f32 = 1.6;
const RING_TOP: f32 = 3.4;
const STOP_AXIS: f32 = 3.8;
const NOSE_TOP: f32 = 5.0;
const CROWN: f32 = 9.6;
const PLAQUE: f32 = 1.5;
const CAGE: f32 = 13.0;
/// A plaque's bronze frame, and the room it leaves round its legend.
const FRAME: f32 = 1.6;
const ROOM: Vec2 = vec2(6.0, 3.6);
/// Fall of the escutcheon's chamfer, and of the lowest cast shadow.
const CHAMFER: f32 = 1.2;
const SHADE: f32 = 2.0;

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

/// One option's plaque, in design points from the spindle.
struct Plaque {
    centre: Vec2,
    half: Vec2,
}

impl Plaque {
    /// A plaque of half-size `half` berthed on `bearing`: level, its near end
    /// on the bearing, and nowhere inside the berth circle. A plaque straight
    /// above the spindle is centred on it.
    fn berthed(bearing: f32, half: Vec2) -> Self {
        let (sine, cosine) = bearing.sin_cos();
        let centre = if sine.abs() < 1e-3 {
            vec2(0.0, -(BERTH + half.y))
        } else {
            let abreast = BERTH / sine.abs();
            let range = if abreast * cosine.abs() <= half.y {
                abreast
            } else {
                half.y * cosine.abs() + (BERTH * BERTH - (half.y * sine).powi(2)).sqrt()
            };
            vec2(range * sine + half.x.copysign(sine), -range * cosine)
        };
        Self { centre, half }
    }

    fn rect(&self) -> Rect {
        Rect::from_center_size(self.centre.to_pos2(), self.half * 2.0)
    }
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
        fitted: bool,
        locked: bool,
    ) -> Vec<Landmark> {
        let scale = rose.scale;
        let mut font = TypeRole::Label.monospace(ui.style());
        font.size *= scale;
        let bearings = rose.bearings();
        *value = (*value).min(bearings.len().saturating_sub(1));
        let legends = rose
            .options
            .iter()
            .zip(&bearings)
            .map(|(option, bearing)| {
                let galley = ui.painter().layout_no_wrap(
                    (*option).to_owned(),
                    font.clone(),
                    Color32::PLACEHOLDER,
                );
                let plaque = Plaque::berthed(*bearing, galley.size() * 0.5 / scale + ROOM);
                (plaque, galley)
            })
            .collect::<Vec<_>>();

        // The mechanism allocates its whole painted envelope, cast shadow included.
        let mut bounds = Rect::from_center_size(Pos2::ZERO, Vec2::splat(2.0 * (FACE + CHAMFER)));
        for (plaque, _) in &legends {
            bounds = bounds.union(plaque.rect());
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
        let face = Rect::from_center_size(spindle, Vec2::splat(2.0 * FACE * scale));
        let response = ui.interact(face, id, Sense::click_and_drag());
        let mut struck = None;
        for (index, (plaque, _)) in legends.iter().enumerate() {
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
            .filter(|offset| offset.length() > CAP)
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
            track: &track,
            bearings: &bearings,
            carriage,
            chosen: *value,
            gripped: response.hovered() || response.dragged(),
            fitted,
            locked,
        };
        let spot =
            |point: Vec3| spindle + vec2(point.x, point.y) * (scale * EYE_Z / (EYE_Z - point.z));

        // The flutes shear the water round the knob; a struck buffer hammers
        // what the nose was pushing.
        self.swept += motion.travel / ARC;
        if self.swept.abs() >= SWIRL {
            swirl_wake(water, spindle, KNOB * scale, self.swept);
            self.swept = 0.0;
        }
        for (side, outward) in [(0_usize, -1.0_f32), (1, 1.0)] {
            if motion.struck[side] > HAMMER_PACE {
                water.poke(
                    Rect::from_center_size(
                        spot(polar(STOP, works.rest(side, outward), STOP_AXIS)),
                        Vec2::splat(8.0 * scale),
                    ),
                    Poke::ring(HAMMER * motion.struck[side] / PACE),
                );
            }
        }

        let mut landmarks = works.landmarks(&spot);
        if let Some((plaque, _)) = legends.first() {
            landmarks.push(Landmark {
                name: "PLAQUE",
                at: spindle + (plaque.centre + vec2(0.0, plaque.half.y)) * scale,
                fore: false,
            });
        }
        if ui.is_rect_visible(envelope) {
            let painter = ui.painter();
            for (index, (plaque, galley)) in legends.into_iter().enumerate() {
                let at = spindle + plaque.centre * scale;
                let plate = beveled_slab(0.0, 0.0, plaque.half.x, plaque.half.y, 0.0, PLAQUE, 0.8);
                let mut batch = ForgeBatch::with_scale(at, scale);
                batch.shadow(&plate, 0.0, 140);
                batch.forge(&plate, Material::Bronze(0.95));
                batch.forge(
                    &floor_quad(plaque.half.x - FRAME, plaque.half.y - FRAME, PLAQUE + 0.02),
                    Material::Abyss,
                );
                batch.paint(painter);
                let ink = if index == *value {
                    chrome::HOT
                } else {
                    chrome::TEXT
                };
                painter.galley(at - galley.size() * 0.5, galley, ink);
            }
            let mut batch = ForgeBatch::with_scale(spindle, scale);
            works.forge(&mut batch);
            batch.paint(painter);
            // The lit jewel spills on the escutcheon round it.
            if let Some(bearing) = bearings.get(*value) {
                let [red, green, blue] = LAMP.map(|channel| channel as u8);
                let lamp = Color32::from_rgb(red, green, blue);
                let jewel = spot(polar(JEWEL, *bearing, FACE_TOP + 1.0));
                let _ = painter.circle_filled(jewel, 5.5 * scale, lamp.gamma_multiply(0.10));
                let _ = painter.circle_filled(jewel, 3.6 * scale, lamp.gamma_multiply(0.16));
            }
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
struct Works<'a> {
    track: &'a Track<'a>,
    bearings: &'a [f32],
    carriage: Carriage,
    chosen: usize,
    gripped: bool,
    /// Whether the crown's cover hides the hitch.
    fitted: bool,
    locked: bool,
}

impl Works<'_> {
    fn angle(&self) -> f32 {
        self.carriage.place / ARC
    }

    /// Where the detent ball's centre stands.
    fn ball(&self) -> Vec3 {
        let seat = self.track.seat(self.carriage.place);
        polar(LAND - BALL + DEPTH * seat, self.angle(), RING_TOP - BALL)
    }

    /// Bearing of one buffer's head at rest: where the nose's flank meets it.
    fn rest(&self, side: usize, outward: f32) -> f32 {
        let taper = (STOP - NOSE[0]) / (NOSE[1] - NOSE[0]);
        let flank = FLANK[0] + (FLANK[1] - FLANK[0]) * taper;
        self.track.reach[side] / ARC + outward * flank / STOP
    }

    /// Every named part, for an anatomy plate.
    fn landmarks(&self, spot: &impl Fn(Vec3) -> Pos2) -> Vec<Landmark> {
        let angle = self.angle();
        let spindle = spot(Vec3::ZERO);
        let station = |index: usize| self.bearings.get(index).copied().unwrap_or(0.0);
        let last = self.bearings.len().saturating_sub(1);
        [
            ("FLUTED KNOB", polar(KNOB - 4.0, angle + 1.1, CROWN)),
            ("SPINDLE", polar(0.0, 0.0, CROWN + 1.2)),
            ("HITCH SPRING", polar(HITCH, angle + PI - 0.4, CROWN)),
            ("DETENT BALL", self.ball() + UP * BALL),
            (
                "DETENT RING",
                polar(
                    f32::midpoint(LAND, RING),
                    station(0) + PITCH * 0.5,
                    RING_TOP,
                ),
            ),
            ("PILOT JEWEL", polar(JEWEL, station(last), FACE_TOP + 1.6)),
            (
                "SPRUNG BUFFER",
                polar(STOP, self.rest(1, 1.0) + BUFFER * 0.5, STOP_AXIS),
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
        let face = cylinder_z(0.0, 0.0, 0.0, FACE_TOP, FACE + CHAMFER, FACE, 48);
        batch.shadow(&face, 0.0, 150);
        batch.forge(&face, Material::Darkened(1.0));
        batch.forge(&detent_ring(self.track), Material::BluedSteel(1.0));
        for (index, bearing) in self.bearings.iter().enumerate() {
            // Each notch's bearing is engraved across the ring and filled
            // with bone: the notch points at its jewel, the jewel at its
            // plaque.
            let mark = [LAND + DEPTH + 0.5, RING - 0.6];
            batch.forge(
                &prism(
                    &swung(
                        *bearing,
                        [
                            [mark[0], -0.45],
                            [mark[1], -0.45],
                            [mark[1], 0.45],
                            [mark[0], 0.45],
                        ],
                    ),
                    [RING_TOP, RING_TOP + 0.03],
                ),
                Material::BoneEnamel(1.0),
            );
            let seat = polar(JEWEL, *bearing, FACE_TOP);
            batch.forge(
                &torus_ring(seat.x, seat.y, FACE_TOP + 0.2, 2.6, 0.7, 14, 6),
                Material::Bronze(1.05),
            );
            let lit = index == self.chosen;
            batch.forge(
                &sphere_dome(seat.x, seat.y, FACE_TOP, 2.0, 2.0, 1.6, 5, 10, true),
                Material::JewelGlass {
                    tint: LAMP.map(|channel| channel * if lit { 1.0 } else { UNLIT }),
                    glow: if lit { 1.4 } else { 0.0 },
                },
            );
        }

        let angle = self.angle();
        let (body, _) = fluted_knob(KNOB, 1.6, FACE_TOP + 0.3, CROWN, 12, angle);
        let nose = prism(
            &swung(
                angle,
                [
                    [NOSE[0], -FLANK[0]],
                    [NOSE[1], -FLANK[1]],
                    [NOSE[1], FLANK[1]],
                    [NOSE[0], FLANK[0]],
                ],
            ),
            [FACE_TOP + 0.5, NOSE_TOP],
        );
        batch.shadow(&body, FACE_TOP, 150);
        batch.shadow(&nose, FACE_TOP, 120);
        for (side, outward) in [(0_usize, -1.0_f32), (1, 1.0)] {
            let depression = self.carriage.stops[side].min(self.track.stop.stroke);
            for (model, material) in buffer(self.rest(side, outward), outward, depression) {
                batch.shadow(&model, FACE_TOP, 100);
                batch.forge(&model, material);
            }
        }
        let ball = self.ball();
        batch.forge(
            &sphere_dome(ball.x, ball.y, ball.z, BALL, BALL, BALL, 5, 10, true),
            Material::Polished,
        );
        // One bone line runs out along the nose and the crown, to meet the
        // bone mark of the notch it is seated in.
        let line = |reach: [f32; 2], height: f32| {
            prism(
                &swung(
                    angle,
                    [
                        [reach[0], -0.55],
                        [reach[1], -0.55],
                        [reach[1], 0.55],
                        [reach[0], 0.55],
                    ],
                ),
                [height, height + 0.03],
            )
        };
        batch.forge(&nose, Material::Bronze(1.0));
        batch.forge(
            &line([NOSE[0], NOSE[1] - 0.6], NOSE_TOP),
            Material::BoneEnamel(1.0),
        );
        batch.forge(
            &body,
            Material::Bronze(if self.gripped { 1.14 } else { 1.0 }),
        );
        batch.forge(&line([CAP, KNOB - 3.0], CROWN), Material::BoneEnamel(1.0));

        // The sprung hitch, shown through a window in the crown: the
        // spindle's pin between the two springs that haul the knob after it.
        let drive = self.carriage.drive / ARC;
        if !self.fitted {
            let aft = angle + PI;
            let pin = aft + (drive - angle).clamp(0.25 - WINDOW, WINDOW - 0.25);
            batch.forge(
                &sector(
                    [HITCH - 1.6, HITCH + 1.6],
                    [aft - WINDOW, aft + WINDOW],
                    CROWN + 0.02,
                ),
                Material::Abyss,
            );
            for end in [-1.0, 1.0] {
                batch.forge(
                    &coil(
                        polar(HITCH, aft + end * WINDOW, CROWN + 0.1),
                        polar(HITCH, pin + end * 1.1 / HITCH, CROWN + 0.1),
                        1.1,
                        3.0,
                        0.3,
                    ),
                    Material::Pewter(1.35),
                );
            }
            let stud = polar(HITCH, pin, CROWN);
            batch.forge(
                &cylinder_z(stud.x, stud.y, CROWN - 0.4, CROWN + 1.0, 1.15, 1.0, 10),
                Material::Polished,
            );
        }

        // The cap's slot is the drive; the bone line is the knob. They part
        // while the hitch is strained and close as it rings down.
        batch.forge(
            &cylinder_z(0.0, 0.0, CROWN, CROWN + 1.2, CAP, CAP - 0.5, 18),
            Material::BluedSteel(1.15),
        );
        let slot = CAP - 1.2;
        batch.forge(
            &prism(
                &swung(
                    drive,
                    [[-slot, -0.5], [slot, -0.5], [slot, 0.5], [-slot, 0.5]],
                ),
                [CROWN + 1.2, CROWN + 1.22],
            ),
            Material::Abyss,
        );
        if self.locked {
            batch.forge(&cage(), Material::BluedSteel(1.1));
        }
    }
}

/// The detent ring: an annulus whose bore carries one notch per station, each
/// cut to the profile the equation of motion gives its flanks.
fn detent_ring(track: &Track<'_>) -> Model {
    const STEPS: usize = 144;
    let rim = |step: usize| {
        let bearing = TAU * step as f32 / STEPS as f32 - PI;
        (bearing, LAND + DEPTH * track.seat(bearing * ARC))
    };
    let mut model = Model::default();
    for step in 0..STEPS {
        let [(from, from_bore), (to, to_bore)] = [rim(step), rim(step + 1)];
        let level = |radius: f32, bearing: f32| Vertex::new(polar(radius, bearing, RING_TOP), UP);
        model.quad([
            level(from_bore, from),
            level(to_bore, to),
            level(RING, to),
            level(RING, from),
        ]);
        let bore = |radius: f32, bearing: f32, height: f32| {
            Vertex::new(polar(radius, bearing, height), polar(-1.0, bearing, 0.0))
        };
        model.quad([
            bore(from_bore, from, FACE_TOP),
            bore(to_bore, to, FACE_TOP),
            bore(to_bore, to, RING_TOP),
            bore(from_bore, from, RING_TOP),
        ]);
        let chamfer = |radius: f32, bearing: f32, height: f32| {
            Vertex::new(
                polar(radius, bearing, height),
                (polar(1.0, bearing, 0.0) + UP).normalized(),
            )
        };
        model.quad([
            chamfer(RING, from, RING_TOP),
            chamfer(RING, to, RING_TOP),
            chamfer(RING + 0.7, to, FACE_TOP),
            chamfer(RING + 0.7, from, FACE_TOP),
        ]);
    }
    model
}

/// A flat annular sector at `height`, facing up.
fn sector(radii: [f32; 2], bearings: [f32; 2], height: f32) -> Model {
    const STEPS: usize = 12;
    let at = |radius: f32, step: usize| {
        let bearing = bearings[0] + (bearings[1] - bearings[0]) * step as f32 / STEPS as f32;
        Vertex::new(polar(radius, bearing, height), UP)
    };
    let mut model = Model::default();
    for step in 0..STEPS {
        model.quad([
            at(radii[0], step),
            at(radii[1], step),
            at(radii[1], step + 1),
            at(radii[0], step + 1),
        ]);
    }
    model
}

/// One sprung buffer standing in the channel between knob and ring: a post,
/// and a plunger whose head rests at bearing `rest`, `outward` of the nose,
/// driven back by `depression`.
fn buffer(rest: f32, outward: f32, depression: f32) -> [(Model, Material); 4] {
    let on_axis = |bearing: f32| polar(STOP, bearing, STOP_AXIS);
    let face = rest + outward * depression / ARC;
    let neck = face + outward * 1.4 / STOP;
    let post = rest + outward * BUFFER;
    let foot = on_axis(post);
    [
        (
            cylinder_segment(on_axis(post), on_axis(neck), 0.6, 0.6, 6),
            Material::Polished,
        ),
        (
            coil(on_axis(post), on_axis(neck), 1.3, 3.5, 0.32),
            Material::Pewter(1.35),
        ),
        (
            cylinder_segment(on_axis(neck), on_axis(face), 1.6, 1.6, 10),
            Material::Bronze(1.1),
        ),
        (
            cylinder_z(foot.x, foot.y, FACE_TOP, STOP_AXIS + 2.2, 1.7, 1.5, 10),
            Material::Bronze(1.0),
        ),
    ]
}

/// The Lockout Grille: a wire guard standing off the ring, filling the hand
/// volume over the knob.
fn cage() -> Model {
    const HOOP: usize = 32;
    let wire = |from: Vec3, to: Vec3| cylinder_segment(from, to, 0.75, 0.75, 6);
    // Seen from over the spindle the raised rim swells; it must still fall
    // inside the pilot jewels.
    let rim = LAND + 0.8;
    let mut model = Model::default();
    for radius in [rim, rim * 0.5] {
        for step in 0..HOOP {
            let [from, to] = [step, step + 1].map(|step| TAU * step as f32 / HOOP as f32);
            model.append(wire(polar(radius, from, CAGE), polar(radius, to, CAGE)));
        }
    }
    for spoke in 0..8 {
        let bearing = TAU * (spoke as f32 + 0.5) / 8.0;
        model.append(wire(polar(0.0, bearing, CAGE), polar(rim, bearing, CAGE)));
        if spoke % 2 == 0 {
            model.append(wire(
                polar(rim, bearing, RING_TOP),
                polar(rim, bearing, CAGE),
            ));
        }
    }
    model
}
