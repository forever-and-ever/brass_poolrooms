//! Rotary switch with a fluted knob and one stationary plaque per detent.

use std::{
    f32::consts::{PI, TAU},
    ops::Deref,
};

use brass_foundry::stock::plaque;
use egui::{
    self, Color32, CursorIcon, Key, Mesh, Modifiers, Pos2, Rect, Sense, Vec2, WidgetInfo,
    WidgetType, vec2,
};

use super::{
    ForgedMesh, TypeRole, orthographic,
    selector_motion::{Carriage, Detent, HAMMER, HAMMER_PACE, PACE, Stop, Track},
    tension,
};

mod baked {
    use super::super::{ForgedMesh, ForgedVertex};

    include!(concat!(env!("OUT_DIR"), "/dial_atlas.rs"));

    pub(super) const ROTOR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/dial_poses.bin"));
}

const SWIRL: f32 = 0.1;
const SHADE: f32 = 2.0;
const SQUARE: f32 = 1e-3;

/// A rotary switch: click a plaque, turn the knob, or use the focused
/// switch's arrow, Home, and End keys. The nose points to the selected
/// station; it follows the decision rather than reporting it on arrival.
///
/// Disabling the surrounding UI fits a Lockout Grille over the knob and the
/// full sweep of its nose, leaving the adjacent plaques readable.
pub struct Dial<'a> {
    value: &'a mut usize,
    options: &'a [&'a str],
    submerged: bool,
    scale: f32,
}

impl<'a> Dial<'a> {
    /// Bind a selection to its legends in clockwise order.
    ///
    /// # Panics
    ///
    /// Panics unless there are one to six stations and `value` indexes one.
    pub fn new(value: &'a mut usize, options: &'a [&'a str]) -> Self {
        assert!(
            options.len() <= baked::STATIONS && *value < options.len(),
            "a dial needs one to six stations and a valid selection",
        );
        Self {
            value,
            options,
            submerged: false,
            scale: 1.0,
        }
    }

    /// Use wet bearing drag if this dial is below water. Defaults to dry.
    pub const fn submerged(mut self, submerged: bool) -> Self {
        self.submerged = submerged;
        self
    }

    /// Magnify the assembly for the atelier's anatomy witness.
    #[doc(hidden)]
    #[cfg(feature = "foundry-atelier")]
    pub fn magnified(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// Fit and drive the dial, and report its interaction and water wake.
    pub fn show(self, ui: &mut egui::Ui) -> DialResponse {
        let Self {
            value,
            options,
            submerged,
            scale,
        } = self;
        let layout = Layout::new(ui, options, scale);
        let (id, envelope) = ui.allocate_space(layout.bounds.size() * scale);
        let spindle = envelope.min - layout.bounds.min.to_vec2() * scale;
        let face = Rect::from_center_size(spindle, Vec2::splat(2.0 * baked::GUARD * scale));
        let mut response = ui.interact(face, id, Sense::click_and_drag());
        let enabled = response.enabled();
        if enabled {
            response = response.on_hover_cursor(CursorIcon::PointingHand);
        }
        let mut struck = None;
        for (station, berth) in layout.berths.iter().enumerate() {
            let rect =
                Rect::from_center_size(spindle + berth.center * scale, berth.half * (2.0 * scale));
            let plaque = ui.interact(rect, id.with(station), Sense::CLICK);
            if plaque.clicked_by(egui::PointerButton::Primary) {
                struck = Some(station);
            }
        }

        let mut stations = [0.0; baked::STATIONS];
        let stations = &mut stations[..options.len()];
        for (station, berth) in stations.iter_mut().zip(&layout.berths) {
            *station = berth.bearing * baked::ARC;
        }
        let track = Track {
            stations,
            reach: [
                stations[0] - baked::CLEAR,
                stations[stations.len() - 1] + baked::CLEAR,
            ],
            detent: Detent::BALL,
            stop: Stop::BUFFER,
            wet: submerged,
        };
        let mut dial = ui
            .ctx()
            .data_mut(|data| data.get_temp(id))
            .unwrap_or_else(|| Motion::parked(stations[*value]));
        let previous = *value;
        if enabled {
            let bearing = response
                .interact_pointer_pos()
                .map(|pos| (pos - spindle) / scale)
                .filter(|offset| offset.length() > baked::HUB)
                .map(|offset| offset.x.atan2(-offset.y));
            dial.steer(ui, &response, bearing, struck, &track, value);
            tension(ui, &response);
        } else {
            dial.grip = None;
        }
        if previous != *value {
            response.mark_changed();
        }
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, options[*value]));

        let dt = ui
            .input(|input| input.stable_dt)
            .clamp(1.0 / 240.0, 1.0 / 20.0);
        let motion = dial.carriage.advance(
            dt,
            &track,
            stations[*value],
            dial.grip.map(|grip| grip.haul),
        );
        if motion.live {
            ui.ctx().request_repaint();
        }
        let angle = dial.carriage.place / baked::ARC;
        let impact = motion.struck[0].max(motion.struck[1]);
        dial.swept += motion.travel / baked::ARC;
        let sweep = (dial.swept.abs() >= SWIRL).then(|| std::mem::take(&mut dial.swept));
        let impact = (impact > HAMMER_PACE).then(|| {
            let nose = spindle + radial(baked::NOSE, angle) * scale;
            (
                Rect::from_center_size(nose, Vec2::splat(8.0 * scale)),
                HAMMER * impact / PACE,
            )
        });
        let wake = (sweep.is_some() || impact.is_some()).then_some(DialWake {
            spindle,
            radius: baked::KNOB * scale,
            sweep,
            impact,
        });
        ui.ctx().data_mut(|data| {
            let _old = data.insert_temp(id, dial);
        });
        if ui.is_rect_visible(envelope) {
            layout.paint(
                ui,
                spindle,
                scale,
                angle,
                enabled,
                response.hovered() || response.dragged(),
            );
        }

        DialResponse {
            response,
            wake,
            #[cfg(feature = "foundry-atelier")]
            anatomy: DialAnatomy {
                spindle,
                angle,
                scale,
                plaque: spindle
                    + (layout.berths[0].center + vec2(0.0, layout.berths[0].half.y)) * scale,
            },
        }
    }
}

fn radial(radius: f32, bearing: f32) -> Vec2 {
    let (sin, cos) = bearing.sin_cos();
    vec2(radius * sin, -radius * cos)
}

#[derive(Clone, Copy)]
struct Grip {
    haul: f32,
    bearing: Option<f32>,
}

#[derive(Clone, Copy)]
struct Motion {
    carriage: Carriage,
    grip: Option<Grip>,
    swept: f32,
}

impl Motion {
    fn parked(station: f32) -> Self {
        Self {
            carriage: Carriage::parked(station),
            grip: None,
            swept: 0.0,
        }
    }

    fn steer(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        bearing: Option<f32>,
        struck: Option<usize>,
        track: &Track<'_>,
        value: &mut usize,
    ) {
        use egui::PointerButton::Primary;

        if response.drag_started_by(Primary) {
            self.grip = Some(Grip {
                haul: self.carriage.place,
                bearing,
            });
        }
        if let Some(grip) = &mut self.grip
            && let Some(bearing) = bearing
        {
            if let Some(last) = grip.bearing {
                let swept = (bearing - last + PI).rem_euclid(TAU) - PI;
                grip.haul = (grip.haul + swept * baked::ARC).clamp(
                    track.reach[0] - track.stop.stroke,
                    track.reach[1] + track.stop.stroke,
                );
            }
            grip.bearing = Some(bearing);
        }
        if response.drag_stopped_by(Primary) && self.grip.take().is_some() {
            *value = track.nearest(self.carriage.place);
        } else if response.clicked_by(Primary)
            && let Some(bearing) = bearing
        {
            *value = track.nearest(bearing * baked::ARC);
        }
        if let Some(station) = struck {
            *value = station;
        }
        if struck.is_some() || response.clicked_by(Primary) {
            response.request_focus();
        }
        if response.has_focus() {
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
            let last = track.stations.len() - 1;
            ui.input_mut(|input| {
                let mut key = |key| input.consume_key(Modifiers::NONE, key);
                if key(Key::ArrowLeft) | key(Key::ArrowDown) {
                    *value = value.saturating_sub(1);
                }
                if key(Key::ArrowRight) | key(Key::ArrowUp) {
                    *value = (*value + 1).min(last);
                }
                if key(Key::Home) {
                    *value = 0;
                }
                if key(Key::End) {
                    *value = last;
                }
            });
        }
    }
}

struct Berth {
    legend: orthographic::Plaque,
    bearing: f32,
    half: Vec2,
    center: Vec2,
    cast: ForgedMesh,
}

impl Berth {
    fn rect(&self) -> Rect {
        Rect::from_center_size(self.center.to_pos2(), self.half * 2.0)
    }

    fn paint(&self, painter: &egui::Painter, spindle: Pos2, scale: f32) {
        let pos = spindle + self.center * scale;
        let excess = self.half - vec2(baked::HALF_X, baked::HALF_Y);
        let mut mesh = Mesh::default();
        orthographic::lay(&mut mesh, self.cast, pos, scale, |[x, y]| {
            // The ends and spur are rigid; only their intervening spans
            // take up the variable width and height of the inscription.
            let x = if x == 0.0 || (self.bearing == 0.0 && x.abs() < 8.0) {
                x
            } else {
                x + x.signum() * excess.x
            };
            let y = if y.abs() < 3.0 {
                y
            } else {
                y + y.signum() * excess.y
            };
            [x, y]
        });
        let _shape = painter.add(mesh);
        self.legend.stamp(painter, pos);
    }
}

struct Layout {
    berths: Vec<Berth>,
    bounds: Rect,
}

impl Layout {
    fn new(ui: &egui::Ui, options: &[&str], scale: f32) -> Self {
        let mut font = TypeRole::Label.monospace(ui.style());
        font.size *= scale;
        let count = options.len();
        let mut berths = Vec::with_capacity(count);
        for (station, option) in options.iter().enumerate() {
            let centered = station as f32 - (count as f32 - 1.0) * 0.5;
            let bearing = centered * baked::PITCH;
            let legend = orthographic::Plaque::new(ui.painter(), option, font.clone());
            let half = legend.size() * (0.5 / scale) + Vec2::from(plaque::ROOM);
            let radial = radial(1.0, bearing);
            let side = |axis: f32| {
                if axis.abs() < SQUARE {
                    0.0
                } else {
                    axis.signum()
                }
            };
            let center =
                radial * baked::BERTH + vec2(side(radial.x) * half.x, side(radial.y) * half.y);
            let cast = if centered == 0.0 {
                baked::CENTRE[0]
            } else if count.is_multiple_of(2) {
                baked::HALF[(centered + 2.5) as usize]
            } else {
                baked::WHOLE[(centered + if centered < 0.0 { 2.0 } else { 1.0 }) as usize]
            };
            berths.push(Berth {
                legend,
                bearing,
                half,
                center,
                cast,
            });
        }
        if !count.is_multiple_of(2) {
            let index = count / 2;
            let own = berths[index].rect();
            let range = berths
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, berth)| berth.rect())
                .filter(|other| other.left() < own.right() && own.left() < other.right())
                .fold(baked::BERTH, |range, other| {
                    range.max(plaque::GAP - other.top())
                });
            let reach = ((range - baked::BERTH) / baked::REACH_STEP).ceil() as usize;
            let reach = reach.min(baked::CENTRE.len() - 1);
            berths[index].cast = baked::CENTRE[reach];
            berths[index].center.y -= reach as f32 * baked::REACH_STEP;
        }
        let mut bounds = Rect::from_center_size(Pos2::ZERO, Vec2::splat(2.0 * baked::POINT));
        for plaque in &berths {
            bounds = bounds.union(plaque.rect());
        }
        bounds.max.y += SHADE;
        Self { berths, bounds }
    }

    fn paint(
        &self,
        ui: &egui::Ui,
        spindle: Pos2,
        scale: f32,
        angle: f32,
        enabled: bool,
        gripped: bool,
    ) {
        let mut painter = ui.painter().clone();
        if !enabled {
            painter.set_opacity(1.0);
        }
        for berth in &self.berths {
            berth.paint(&painter, spindle, scale);
        }
        let mut mesh = Mesh::default();
        if !enabled {
            orthographic::fixed(&mut mesh, baked::GRILLE_SHADOW, spindle, scale);
        }
        rotor(&mut mesh, spindle, scale, angle, gripped && enabled);
        if !enabled {
            orthographic::fixed(&mut mesh, baked::GRILLE, spindle, scale);
        }
        let _shape = painter.add(mesh);
    }
}

fn rotor(mesh: &mut Mesh, spindle: Pos2, scale: f32, angle: f32, gripped: bool) {
    let center = baked::TICKS as i32;
    let tick = ((angle / baked::STEP).round() as i32).clamp(-center, center);
    let [shadow, rest, gripped_pose] = baked::POINTERS[(tick + center) as usize];
    let knob = 3 * tick.rem_euclid(baked::PHASES) as usize;
    orthographic::fixed(mesh, shadow, spindle, scale);
    knob_pose(mesh, spindle, scale, knob);
    orthographic::fixed(
        mesh,
        if gripped { gripped_pose } else { rest },
        spindle,
        scale,
    );
    knob_pose(mesh, spindle, scale, knob + 1 + usize::from(gripped));
}

fn knob_pose(mesh: &mut Mesh, spindle: Pos2, scale: f32, frame: usize) {
    let slice = &baked::ROTOR[baked::RANGES[frame]..baked::RANGES[frame + 1]];
    let (header, body) = slice.split_at(2);
    let count = usize::from(u16::from_le_bytes([header[0], header[1]]));
    let (vertices, indices) = body.split_at(count * 8);
    let base = mesh.vertices.len() as u32;
    for [x0, x1, y0, y1, r, g, b, a] in vertices.as_chunks::<8>().0 {
        let x = f32::from(i16::from_le_bytes([*x0, *x1]));
        let y = f32::from(i16::from_le_bytes([*y0, *y1]));
        mesh.colored_vertex(
            spindle + vec2(x, y) * (scale / 512.0),
            Color32::from_rgba_unmultiplied(*r, *g, *b, *a),
        );
    }
    mesh.indices.extend(
        indices
            .as_chunks::<2>()
            .0
            .iter()
            .map(|index| base + u32::from(u16::from_le_bytes(*index))),
    );
}

/// Interaction and water forcing from one [Dial] frame.
#[must_use = "the response carries both egui state and the knob's wake"]
pub struct DialResponse {
    response: egui::Response,
    wake: Option<DialWake>,
    #[cfg(feature = "foundry-atelier")]
    anatomy: DialAnatomy,
}

impl DialResponse {
    /// Read the turning or impact wake emitted by this frame.
    pub const fn wake(&self) -> Option<DialWake> {
        self.wake
    }

    /// Attach a tooltip while retaining the wake.
    pub fn on_hover_text(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.response = self
            .response
            .on_hover_text(super::typography::label_hover_text(text));
        self
    }

    /// Discard the wake and return the ordinary egui response.
    pub fn into_response(self) -> egui::Response {
        self.response
    }

    /// Where the anatomy witness's captions attach in this frame.
    #[doc(hidden)]
    #[cfg(feature = "foundry-atelier")]
    pub fn landmarks(&self) -> [(&'static str, Pos2, bool); 5] {
        let DialAnatomy {
            spindle,
            angle,
            scale,
            plaque,
        } = self.anatomy;
        let [knob, rivet, nose, flute] = [
            ("KNOB", radial(baked::KNOB - 4.0, angle + 1.1)),
            ("RIVET", Vec2::ZERO),
            (
                "NOSE",
                radial(f32::midpoint(baked::KNOB, baked::NOSE), angle),
            ),
            (
                "FLUTE",
                radial(
                    baked::KNOB - 0.5 * baked::FLUTE,
                    angle - 2.5 * TAU / baked::FLUTES,
                ),
            ),
        ]
        .map(|(name, point)| (name, spindle + point * scale, point.y < 0.0));
        [knob, rivet, nose, flute, ("PLAQUE", plaque, false)]
    }
}

#[cfg(feature = "foundry-atelier")]
struct DialAnatomy {
    spindle: Pos2,
    angle: f32,
    scale: f32,
    plaque: Pos2,
}

impl Deref for DialResponse {
    type Target = egui::Response;

    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

/// Angular travel that shears the water, or a nose striking its stop.
#[derive(Clone, Copy, Debug)]
pub struct DialWake {
    spindle: Pos2,
    radius: f32,
    sweep: Option<f32>,
    impact: Option<(Rect, f32)>,
}

impl DialWake {
    /// The centre and radius of the turning knob.
    pub const fn knob(self) -> (Pos2, f32) {
        (self.spindle, self.radius)
    }

    /// Angular travel in radians accumulated since the preceding swirl.
    pub const fn sweep(self) -> Option<f32> {
        self.sweep
    }

    /// Footprint and signed pressure of a nose striking the stop.
    pub const fn impact(self) -> Option<(Rect, f32)> {
        self.impact
    }
}
