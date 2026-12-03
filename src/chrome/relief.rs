//! A pressing: one brass part resolved to device pixels from its own surface.
//!
//! A blank's faces, the mark a punch sinks into its crown and the scratches
//! its finishing left are one field of heights. Every device pixel is
//! resolved from samples of that field, each lit by the rig past whatever
//! stands in its way, closed in by the cavity around it and darkened where
//! patina or blacking lodges. Dimensions are in points, so a finer raster
//! shows more of the same object; only a mark's stems are moved, onto the
//! raster they will be read on, as a typeface is fitted to a small size.

use std::{collections::HashMap, f32::consts::TAU, sync::Arc};

use brass_foundry::Vec3;
use egui::{
    Color32, ColorImage, Pos2, Rect, TextureHandle, TextureOptions, Vec2, mutex::Mutex, pos2, vec2,
};

use super::{
    MechanismSize,
    foundry::{
        DANGER_PAINT, LOVE_PAINT,
        law::{
            CASING_RIM_BEVEL, CASING_RIM_RISE, MOMENTARY_CASING_INSET, MONOGLYPH_BEVEL_DEPTH,
            MONOGLYPH_REST, RIM_WIDTH, momentary_gauge,
        },
        optics::{self, Candidate, EYE, Lay, Sky, share, smoothstep},
    },
    monoglyph::ETCH_INK_PER_CROWN,
};

/// How bright the cavity's own brass stands in for the sky it hides.
const BOUNCE: f32 = 0.6;
/// A mark whose mean stroke would fall below this many device pixels is cut
/// wider, as a typeface is for a small optical size. A proud stroke has only
/// its own brightness to be read by and is held wider than a sunk one.
const LEAST_STROKE: f32 = 1.5;
const LEAST_LAND: f32 = 1.75;
/// The share of a stroke's half-width its wall and cove may take. The rest
/// is floor, which carries the mark's tone at every size.
const WALL_SHARE: f32 = 0.35;
/// Slope of a punch's wall from the crown's plane, and the radius its toe
/// meets the floor at for each point of depth.
const DRAFT: f32 = 1.308_997;
const COVE: f32 = 0.55;
/// How far from a mark the metal a punch throws up dies away, in points.
const UPSET_RUN: f32 = 0.8;
/// Pitch of a punched floor's coarsest grain and its rise, in points. Two
/// finer octaves ride on it: a raster too coarse for those still shows this
/// one.
const GRAIN_PITCH: f32 = 2.4;
const GRAIN_RISE: f32 = 0.16;
/// Length and pitch of a lay's coarsest scratches and the rise of a full
/// tooth, in points.
const LAY_RUN: f32 = 11.0;
const LAY_PITCH: f32 = 1.3;
const LAY_RISE: f32 = 0.05;
/// Pitch of the undulation a hand-dressed face is left with and the rise of
/// a full waviness, in points.
const WAVE_PITCH: f32 = 7.0;
const WAVE_RISE: f32 = 0.2;
/// Pitch of the screen an enamel was pulled through, in points.
const WEAVE_PITCH: f32 = 0.7;
/// The share of a recess's depth a wiping rag reaches into: hardly any of a
/// stroke narrower than the first half-width, in points, and this much of
/// one broader than the second. Below that, how much blacking the floor's
/// high grain has shed.
const WIPE: [f32; 2] = [0.12, 0.6];
const WIPE_HALF: [f32; 2] = [0.6, 2.5];
const BLACKING_BREAK: f32 = 0.14;
/// The polish a punch leaves on the metal it drags down, in percent.
const BURNISH: u8 = 88;
/// What blacking returns of the light on it.
const BLACKING: [f32; 3] = [0.040, 0.031, 0.024];
/// What a full patina leaves of the brass under it.
const PATINA: [f32; 3] = [0.46, 0.36, 0.27];
/// How far in from a crown's edge handling keeps the brass bright, in points.
const WEAR: f32 = 1.2;
/// Rise of a crown's middle over its edge, in points.
const CROWNING: f32 = 0.22;
/// How much of the plunger's light a casing returns.
const CASING_EXPOSURE: f32 = 0.58;
/// A proud mark's ink per crown, the brass rim left round its field, and the
/// field's corner radius, in points.
const CAMEO_INK_PER_CROWN: f32 = 0.60;
const CAMEO_RIM: f32 = 1.0;
const FIELD_CORNER: f32 = 1.4;
/// How much brighter than the crown a proud mark is buffed.
const LAND_POLISH: f32 = 1.3;
/// Pressings resolved in one frame before the rest wait for the next.
const PRESSINGS_PER_FRAME: u8 = 4;
/// Segments a curve of the outline is flattened into.
const CURVE_STEPS: usize = 10;

/// The punch that sinks a mark and what was done to the recess after.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Punch {
    /// Floor below the crown, in hundredths of a point.
    pub(crate) depth: u8,
    /// Radius the crown's edge is dragged down at, in hundredths of a point:
    /// the die roll.
    pub(crate) roll: u8,
    /// Height of the metal thrown up round the mark, in hundredths of a
    /// point.
    pub(crate) upset: u8,
    /// How much blacking the wiped recess still holds, in percent.
    pub(crate) blacking: u8,
    /// Whether the mark's stems are moved onto the raster.
    pub(crate) fitted: bool,
}

/// The cross-section a punch leaves in a stroke, in points and radians: the
/// crown's edge rolls over at `roll`, a wall drops at `draft` and meets the
/// floor at `cove`.
#[derive(Clone, Copy)]
struct Section {
    depth: f32,
    roll: f32,
    cove: f32,
    draft: f32,
}

impl Section {
    /// A section of this depth. One too shallow for its radii has no wall,
    /// and turns from roll to cove at a gentler slope.
    fn new(depth: f32, roll: f32, cove: f32) -> Self {
        let turn = (1.0 - depth / (roll + cove).max(1e-4))
            .clamp(-1.0, 1.0)
            .acos();
        Self {
            depth,
            roll,
            cove,
            draft: DRAFT.min(turn),
        }
    }

    /// The section `punch` leaves in a stroke of half-width `half`: ground
    /// down until the stroke keeps its floor, so that a fine line is sunk
    /// shallower than a broad one. The roll lies outside the stroke and is
    /// not ground.
    fn fitted(punch: Punch, half: f32) -> Self {
        let (depth, roll) = (hundredths(punch.depth), hundredths(punch.roll));
        let [_, wall, cove] = Self::new(depth, roll, COVE * depth).runs();
        let fit = (WALL_SHARE * half / (wall + cove).max(1e-4)).min(1.0);
        Self::new(depth * fit, roll, COVE * depth * fit)
    }

    /// Horizontal runs of the roll, the wall and the cove.
    fn runs(self) -> [f32; 3] {
        let (sin, cos) = self.draft.sin_cos();
        let wall_drop = (self.depth - (self.roll + self.cove) * (1.0 - cos)).max(0.0);
        [
            self.roll * sin,
            wall_drop * cos / sin.max(1e-4),
            self.cove * sin,
        ]
    }

    /// Depth below the crown, `inside` points within the outline.
    fn sink(self, inside: f32) -> f32 {
        let [roll_run, wall_run, cove_run] = self.runs();
        let (sin, cos) = self.draft.sin_cos();
        let along = inside + roll_run;
        if along <= 0.0 {
            0.0
        } else if along < roll_run {
            self.roll - (self.roll * self.roll - along * along).sqrt()
        } else if along < roll_run + wall_run {
            self.roll * (1.0 - cos) + (along - roll_run) * sin / cos
        } else if along < roll_run + wall_run + cove_run {
            let short = roll_run + wall_run + cove_run - along;
            self.depth - (self.cove - (self.cove * self.cove - short * short).sqrt())
        } else {
            self.depth
        }
    }
}

fn hundredths(count: u8) -> f32 {
    f32::from(count) / 100.0
}

/// Pen that flattens a glyph into line segments, in font units with y up.
#[derive(Default)]
struct Tracer {
    segments: Vec<[Vec2; 2]>,
    start: Vec2,
    pen: Vec2,
}

impl Tracer {
    fn line(&mut self, to: Vec2) {
        if to != self.pen {
            self.segments.push([self.pen, to]);
            self.pen = to;
        }
    }
}

impl ttf_parser::OutlineBuilder for Tracer {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start = vec2(x, y);
        self.pen = self.start;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.line(vec2(x, y));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let [a, b, c] = [self.pen, vec2(x1, y1), vec2(x, y)];
        for step in 1..=CURVE_STEPS {
            let t = step as f32 / CURVE_STEPS as f32;
            let s = 1.0 - t;
            self.line(a * (s * s) + b * (2.0 * s * t) + c * (t * t));
        }
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let [a, b, c, d] = [self.pen, vec2(x1, y1), vec2(x2, y2), vec2(x, y)];
        for step in 1..=CURVE_STEPS {
            let t = step as f32 / CURVE_STEPS as f32;
            let s = 1.0 - t;
            self.line(
                a * (s * s * s) + b * (3.0 * s * s * t) + c * (3.0 * s * t * t) + d * (t * t * t),
            );
        }
    }

    fn close(&mut self) {
        self.line(self.start);
    }
}

/// One straight run of an outline that lies across an axis: where it stands
/// on that axis in device pixels, what it spans along the other in points,
/// its length in device pixels, and whether the ink lies beyond it.
struct Run {
    at: f32,
    span: [f32; 2],
    length: f32,
    leading: bool,
}

/// A glyph's outline in points about the centre of its ink, y down.
struct Outline {
    segments: Vec<[Vec2; 2]>,
    area: f32,
    perimeter: f32,
    bounds: [Vec2; 2],
}

impl Outline {
    /// Cut `glyph` from the production typeface so that the longer side of
    /// its ink spans `extent` points.
    fn cut(glyph: char, extent: f32) -> Option<Self> {
        let face = ttf_parser::Face::parse(super::TYPEFACE, 0).ok()?;
        let mut tracer = Tracer::default();
        let ink = face.outline_glyph(face.glyph_index(glyph)?, &mut tracer)?;
        let [left, right] = [ink.x_min, ink.x_max].map(f32::from);
        let [low, high] = [ink.y_min, ink.y_max].map(f32::from);
        let span = (right - left).max(high - low);
        if span <= 0.0 {
            return None;
        }
        let scale = extent / span;
        let place = |point: Vec2| {
            vec2(
                (point.x - f32::midpoint(left, right)) * scale,
                (f32::midpoint(low, high) - point.y) * scale,
            )
        };
        let mut outline = Self {
            segments: tracer
                .segments
                .into_iter()
                .map(|ends| ends.map(place))
                .collect(),
            area: 0.0,
            perimeter: 0.0,
            bounds: [Vec2::ZERO; 2],
        };
        outline.measure();
        Some(outline)
    }

    fn measure(&mut self) {
        let (mut area, mut perimeter) = (0.0, 0.0);
        let mut bounds = [Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)];
        for &[a, b] in &self.segments {
            area += 0.5 * (a.x * b.y - a.y * b.x);
            perimeter += (b - a).length();
            bounds = [bounds[0].min(a), bounds[1].max(a)];
        }
        self.area = f32::abs(area);
        self.perimeter = perimeter;
        self.bounds = bounds;
    }

    /// Distance of `point` from the outline: positive within the ink.
    fn inside(&self, point: Vec2) -> f32 {
        let mut nearest = f32::INFINITY;
        let mut winding = 0_i32;
        for &[a, b] in &self.segments {
            let (edge, to) = (b - a, point - a);
            let along = (to.dot(edge) / edge.length_sq()).clamp(0.0, 1.0);
            nearest = nearest.min((to - edge * along).length_sq());
            let side = edge.x * to.y - edge.y * to.x;
            if a.y <= point.y {
                if b.y > point.y && side > 0.0 {
                    winding += 1;
                }
            } else if b.y <= point.y && side < 0.0 {
                winding -= 1;
            }
        }
        if winding == 0 {
            -nearest.sqrt()
        } else {
            nearest.sqrt()
        }
    }

    /// Fit the outline to a raster of `scale` device pixels a point whose
    /// grid lies `phase` of a pixel from the outline's origin: every stem
    /// takes a whole number of pixels and stands on pixel edges once swollen
    /// by `swell` points, and the outline between stems follows them.
    fn fit(&mut self, scale: f32, phase: Vec2, swell: f32) {
        for axis in 0..2 {
            let pins = self.pins(axis, scale, phase[axis], swell * scale);
            for end in self.segments.iter_mut().flatten() {
                end[axis] = (warp(&pins, end[axis] * scale + phase[axis]) - phase[axis]) / scale;
            }
        }
        self.measure();
    }

    /// The straight runs of the outline that lie across `axis` and are
    /// long enough to be seen as edges, in rising order.
    fn runs(&self, axis: usize, scale: f32, phase: f32) -> Vec<Run> {
        let other = 1 - axis;
        let mut runs: Vec<Run> = Vec::new();
        for &[a, b] in &self.segments {
            let length = ((b[other] - a[other]) * scale).abs();
            if length < 0.35 || ((b[axis] - a[axis]) * scale).abs() > 0.07 * length {
                continue;
            }
            let at = f32::midpoint(a[axis], b[axis]) * scale + phase;
            let span = [a[other].min(b[other]), a[other].max(b[other])];
            let mut probe = (a + b) * 0.5;
            probe[axis] += 0.25 / scale;
            let leading = self.inside(probe) > 0.0;
            match runs
                .iter_mut()
                .find(|run| run.leading == leading && (run.at - at).abs() < 0.2)
            {
                Some(run) => {
                    run.at = (run.at * run.length + at * length) / (run.length + length);
                    run.length += length;
                    run.span = [run.span[0].min(span[0]), run.span[1].max(span[1])];
                }
                None => runs.push(Run {
                    at,
                    span,
                    length,
                    leading,
                }),
            }
        }
        runs.retain(|run| run.length >= 0.9);
        runs.sort_by(|a, b| a.at.total_cmp(&b.at));
        runs
    }

    /// Where the straight runs across `axis` stand and where each should:
    /// pairs of device-pixel coordinates in rising order.
    fn pins(&self, axis: usize, scale: f32, phase: f32, swell: f32) -> Vec<[f32; 2]> {
        let runs = self.runs(axis, scale, phase);
        // A stem is a leading run and the nearest trailing run that faces it.
        let widest = (0.34 * (self.bounds[1] - self.bounds[0]).max_elem() * scale).max(2.5);
        let mut paired = vec![false; runs.len()];
        let mut stems = Vec::new();
        for near in 0..runs.len() {
            if !runs[near].leading {
                continue;
            }
            let facing = (near + 1..runs.len()).find(|&far| {
                let lap = runs[near].span[1].min(runs[far].span[1])
                    - runs[near].span[0].max(runs[far].span[0]);
                !runs[far].leading
                    && !paired[far]
                    && runs[far].at - runs[near].at <= widest
                    && lap * scale > 0.5 * runs[near].length.min(runs[far].length)
            });
            if let Some(far) = facing {
                paired[near] = true;
                paired[far] = true;
                stems.push([runs[near].at - swell, runs[far].at + swell]);
            }
        }

        // Stems are stood in turn, each a whole number of pixels wide and a
        // whole number from the one before it.
        let mut pins = Vec::new();
        let mut last: Option<[f32; 2]> = None;
        for [near, far] in stems {
            let width = (far - near).round().max(1.0);
            let mut place = (0.5 * (near + far - width)).round();
            if let Some([edge, stood]) = last {
                let gap = near - edge;
                if gap < 0.3 {
                    continue;
                }
                place = if gap < 2.5 {
                    stood + gap.round().max(1.0)
                } else {
                    place.max(stood + 2.0)
                };
            }
            pins.push([near + swell, place + swell]);
            pins.push([far - swell, place + width - swell]);
            last = Some([far, place + width]);
        }
        // A run with no partner is the edge of a broad shape, and goes to
        // the nearest pixel edge that keeps it clear of every stem.
        for (run, _) in runs.iter().zip(&paired).filter(|(_, paired)| !**paired) {
            let lean = if run.leading { -swell } else { swell };
            let pin = [run.at, (run.at + lean).round() - lean];
            let clear = pins.iter().all(|other: &[f32; 2]| {
                (pin[0] - other[0]).abs() > 0.75
                    && (pin[1] - other[1]) * (pin[0] - other[0]).signum() >= 0.5
            });
            if clear {
                pins.push(pin);
            }
        }
        pins.sort_by(|a, b| a[0].total_cmp(&b[0]));
        pins
    }
}

/// Where `at` goes when the outline is drawn through `pins`: with its
/// neighbours between two of them, and with the nearest beyond them all.
fn warp(pins: &[[f32; 2]], at: f32) -> f32 {
    let after = pins.partition_point(|pin| pin[0] <= at);
    match (
        after.checked_sub(1).map(|before| pins[before]),
        pins.get(after),
    ) {
        (Some([from, to]), Some(&[next_from, next_to])) => {
            to + (at - from) * (next_to - to) / (next_from - from)
        }
        (Some([from, to]), None) | (None, Some(&[from, to])) => at + to - from,
        (None, None) => at,
    }
}

/// What a sample of a blank is made of.
#[derive(Clone, Copy, PartialEq)]
enum Matter {
    /// Nothing: the bench shows through.
    Absent,
    /// The dark a part stands in.
    Abyss,
    /// What holds a part in the panel: the frame cast round a plunger, or
    /// the sheet bent round one. It is of the casing's own metal.
    Casing,
    /// Brass as it was cut.
    Stock,
    /// Brass a finishing tool was drawn over: it carries the lay, and a
    /// patina wherever handling has not worn it.
    Dressed,
}

/// One point of a blank: its height in points, what it is made of and how
/// far it lies in from the edge handling keeps bright.
#[derive(Clone, Copy)]
struct Site {
    height: f32,
    matter: Matter,
    edge: f32,
}

/// A part before it is marked.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Blank {
    /// A monoglyph's plunger at rest in its cast casing.
    Plunger(MechanismSize),
    /// The plunger a hole of that gauge has room for at rest in a casing of
    /// bent sheet.
    Cased(MechanismSize),
    /// The plaque that names a cased plunger of that gauge: a plate
    /// chamfered all round and riveted at either end, its face as wide as
    /// the plunger's crown.
    Plaque(MechanismSize),
    /// A bevelled plate.
    Plate,
    /// A ball standing half out of the bench.
    Ball,
    /// A turned bar lying down the bench.
    Barrel,
    /// A lead screw lying down the bench.
    Screw,
}

impl Blank {
    const PLATE_HALF: f32 = 15.0;
    const PLATE_BEVEL: f32 = 2.0;
    const BALL: f32 = 9.0;
    const BARREL: [f32; 2] = [7.0, 10.0];
    const SCREW_CORE: f32 = 1.55;
    const SCREW_THREAD: f32 = 0.9;
    const SCREW_LEAD: f32 = 6.23;
    const SCREW_HALF: f32 = 12.0;
    /// A casing's sheet, as the Atelier's standard stock has it: how far it
    /// stands off the sides of its hole, its gauge, the gap a plunger leaves
    /// it, the inside radius of its bends, the width of its open seam and
    /// how far its lip stands proud.
    const SHEET_GAP: f32 = 0.8;
    const SHEET_GAUGE: f32 = 0.6;
    const SHEET_ABUT: f32 = 0.8;
    const SHEET_BEND: f32 = 0.7;
    const SHEET_SEAM: f32 = 0.6;
    const SHEET_PROUD: f32 = 0.5;
    /// A plaque: the land at either end of its face, the margin above and
    /// below it, the height of its face and the width of its chamfer.
    const PLAQUE: [f32; 4] = [6.4, 1.0, 1.5, 0.8];
    /// A plaque's rivets: how far in from an end one stands, its radius and
    /// the rise of its dome.
    const RIVET: [f32; 3] = [3.2, 1.1, 0.6];

    /// Half the body and half the crown of a plunger cased in sheet.
    fn cased(size: MechanismSize) -> [f32; 2] {
        let gauge = momentary_gauge(size.side() as u8);
        let body = gauge.socket_half - (Self::SHEET_GAP + Self::SHEET_GAUGE + Self::SHEET_ABUT);
        [body, body - (gauge.body_half - gauge.top_half)]
    }

    /// Half the rectangle the blank is seen in, in points.
    pub(crate) fn half(self) -> Vec2 {
        match self {
            Self::Plunger(size) | Self::Cased(size) => Vec2::splat(0.5 * size.side()),
            Self::Plaque(size) => {
                let [land, margin, ..] = Self::PLAQUE;
                let [_, face] = Self::cased(size);
                vec2(face + land, face + margin)
            }
            Self::Plate => Vec2::splat(Self::PLATE_HALF),
            Self::Ball => Vec2::splat(Self::BALL),
            Self::Barrel => Self::BARREL.into(),
            Self::Screw => vec2(Self::SCREW_CORE + Self::SCREW_THREAD, Self::SCREW_HALF),
        }
    }

    /// Half the side of the square face a mark may be punched into.
    fn crown(self) -> Option<f32> {
        match self {
            Self::Plunger(size) => Some(momentary_gauge(size.side() as u8).top_half),
            Self::Cased(size) | Self::Plaque(size) => Some(Self::cased(size)[1]),
            Self::Plate | Self::Ball | Self::Barrel | Self::Screw => None,
        }
    }

    fn site(self, point: Vec2) -> Site {
        let absent = Site {
            height: 0.0,
            matter: Matter::Absent,
            edge: 0.0,
        };
        let reach = point.abs().max_elem();
        match self {
            Self::Plunger(size) => {
                let gauge = momentary_gauge(size.side() as u8);
                let casing = gauge.socket_half - MOMENTARY_CASING_INSET;
                let well = casing - RIM_WIDTH;
                let (height, matter) =
                    if reach > casing || (reach <= well && reach > gauge.body_half) {
                        (0.0, Matter::Abyss)
                    } else if reach > well {
                        let shoulder = (casing - reach).min(reach - well) / CASING_RIM_BEVEL;
                        (CASING_RIM_RISE * shoulder.min(1.0), Matter::Casing)
                    } else if reach > gauge.top_half {
                        let down = (reach - gauge.top_half) / (gauge.body_half - gauge.top_half);
                        (MONOGLYPH_REST - MONOGLYPH_BEVEL_DEPTH * down, Matter::Stock)
                    } else {
                        let out = point.length_sq() / (2.0 * gauge.top_half * gauge.top_half);
                        (MONOGLYPH_REST + CROWNING * (1.0 - out), Matter::Dressed)
                    };
                Site {
                    height,
                    matter,
                    edge: gauge.top_half - reach,
                }
            }
            Self::Cased(size) => {
                let hole = 0.5 * size.side();
                let [body, top] = Self::cased(size);
                let lined = hole - Self::SHEET_GAP - Self::SHEET_GAUGE;
                let outer = square(
                    point,
                    hole - Self::SHEET_GAP,
                    Self::SHEET_BEND + Self::SHEET_GAUGE,
                );
                let inner = square(point, lined, Self::SHEET_BEND);
                // The sheet's last run, along the bottom, stops a seam short
                // of the bend it set out from.
                let seam = point.y > 0.0
                    && (0.0..Self::SHEET_SEAM).contains(&(point.x + lined - Self::SHEET_BEND));
                let (height, matter) = if reach > body {
                    if outer > 0.0 && inner < 0.0 && !seam {
                        let shoulder = outer.min(-inner) / CASING_RIM_BEVEL;
                        (Self::SHEET_PROUD * shoulder.min(1.0), Matter::Casing)
                    } else {
                        (0.0, Matter::Abyss)
                    }
                } else if reach > top {
                    let down = (reach - top) / (body - top);
                    (MONOGLYPH_REST - MONOGLYPH_BEVEL_DEPTH * down, Matter::Stock)
                } else {
                    let out = point.length_sq() / (2.0 * top * top);
                    (MONOGLYPH_REST + CROWNING * (1.0 - out), Matter::Dressed)
                };
                Site {
                    height,
                    matter,
                    edge: top - reach,
                }
            }
            Self::Plaque(_) => {
                let [_, _, face, chamfer] = Self::PLAQUE;
                let [inset, radius, rise] = Self::RIVET;
                let half = self.half();
                let rivet = vec2(point.x.abs() - (half.x - inset), point.y).length() / radius;
                if rivet < 1.0 {
                    return Site {
                        height: face + rise * (1.0 - rivet * rivet).sqrt(),
                        matter: Matter::Stock,
                        edge: 0.0,
                    };
                }
                let within = (half - point.abs()).min_elem().max(0.0);
                Site {
                    height: face * (within / chamfer).min(1.0),
                    matter: if within < chamfer {
                        Matter::Stock
                    } else {
                        Matter::Dressed
                    },
                    edge: within - chamfer,
                }
            }
            Self::Plate => {
                let face = Self::PLATE_HALF - Self::PLATE_BEVEL;
                Site {
                    height: Self::PLATE_BEVEL.min(Self::PLATE_HALF - reach),
                    matter: if reach > face {
                        Matter::Stock
                    } else {
                        Matter::Dressed
                    },
                    edge: face - reach,
                }
            }
            Self::Ball => {
                let within = Self::BALL * Self::BALL - point.length_sq();
                if within < 0.0 {
                    return absent;
                }
                Site {
                    height: within.sqrt(),
                    matter: Matter::Dressed,
                    edge: f32::INFINITY,
                }
            }
            Self::Barrel => {
                let [radius, _] = Self::BARREL;
                Site {
                    height: (radius * radius - point.x * point.x).max(0.0).sqrt(),
                    matter: Matter::Dressed,
                    edge: f32::INFINITY,
                }
            }
            Self::Screw => {
                let crest = Self::SCREW_CORE + Self::SCREW_THREAD;
                let turn =
                    point.y / Self::SCREW_LEAD - (point.x / crest).clamp(-1.0, 1.0).asin() / TAU;
                let radius = Self::SCREW_CORE
                    + Self::SCREW_THREAD * (0.5 + 0.5 * (TAU * turn).cos()).powi(2);
                let within = radius * radius - point.x * point.x;
                if within < 0.0 {
                    return absent;
                }
                Site {
                    height: within.sqrt(),
                    matter: Matter::Stock,
                    edge: f32::INFINITY,
                }
            }
        }
    }
}

/// What lies on the floor of a mark.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Floor {
    /// The brass the punch left.
    Bare,
    /// Nothing: the floor is cut away to the dark.
    Void,
    Danger,
    Love,
}

/// A glyph of the production typeface punched into a crown.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Mark {
    pub(crate) glyph: char,
    /// Whether the glyph stands proud at the crown's height in a sunk field,
    /// rather than being sunk itself.
    pub(crate) proud: bool,
    pub(crate) floor: Floor,
    pub(crate) punch: Punch,
}

/// A mark made ready to be punched at one raster.
struct Cut {
    mark: Mark,
    outline: Outline,
    section: Section,
    swell: f32,
    /// Side of a proud mark's field.
    field: Option<f32>,
    /// How far the crown's edge runs before it reaches the wall.
    roll_run: f32,
    /// How far from the wall the punch has dragged the crown.
    drag: f32,
    /// The share of the recess's depth a wiping rag has reached into.
    wipe: f32,
    /// The rectangle the punch moves any metal in.
    reach: [Vec2; 2],
}

impl Cut {
    fn new(mark: Mark, blank: Blank, scale: f32, phase: Vec2) -> Option<Self> {
        let crown = 2.0 * blank.crown()?;
        let (ink, least) = if mark.proud {
            (CAMEO_INK_PER_CROWN, LEAST_LAND)
        } else {
            (ETCH_INK_PER_CROWN, LEAST_STROKE)
        };
        let mut outline = Outline::cut(mark.glyph, crown * ink)?;
        // Half the mean width of a stroke is its area over its perimeter.
        let stroke = outline.area / outline.perimeter;
        let swell = (0.5 * least / scale - stroke).clamp(0.0, 0.5 * stroke);
        if mark.punch.fitted {
            outline.fit(scale, phase, swell);
        }
        let field = mark.proud.then_some(crown - 2.0 * CAMEO_RIM);
        let half = match field {
            None => outline.area / outline.perimeter + swell,
            Some(field) => (field * field - outline.area) / (4.0 * field + outline.perimeter),
        };
        let section = Section::fitted(mark.punch, half);
        let [roll_run, ..] = section.runs();
        let upset = hundredths(mark.punch.upset).signum();
        let margin = Vec2::splat(roll_run + swell + 5.0 * UPSET_RUN * upset);
        let reach = match field {
            None => [outline.bounds[0] - margin, outline.bounds[1] + margin],
            Some(field) => [
                Vec2::splat(-0.5 * field) - margin,
                Vec2::splat(0.5 * field) + margin,
            ],
        };
        Some(Self {
            mark,
            outline,
            section,
            swell,
            field,
            roll_run,
            drag: roll_run + UPSET_RUN * upset,
            wipe: WIPE[0] + (WIPE[1] - WIPE[0]) * smoothstep(WIPE_HALF[0], WIPE_HALF[1], half),
            reach,
        })
    }

    fn reaches(&self, point: Vec2) -> bool {
        let [min, max] = self.reach;
        point.x >= min.x && point.y >= min.y && point.x <= max.x && point.y <= max.y
    }

    /// How far `point` lies within what the punch sinks, and whether it is
    /// on a proud mark's land. A sunk mark keeps its drawn floor and rolls
    /// the crown round it; a proud one shares the roll between its land and
    /// the field, or a fine land would be all shoulder and no top.
    fn inside(&self, point: Vec2) -> (f32, bool) {
        let ink = self.outline.inside(point) + self.swell;
        match self.field {
            None => (ink, false),
            Some(field) => (
                square(point, 0.5 * field, FIELD_CORNER).min(-ink) - 0.5 * self.roll_run,
                ink > 0.0,
            ),
        }
    }
}

/// One sample of a pressing's surface.
#[derive(Clone, Copy)]
struct Sample {
    /// In device pixels above the bench.
    height: f32,
    matter: Matter,
    edge: f32,
    /// The share of the punch's depth this sample was sunk.
    sunk: f32,
    /// The floor's grain here, in `-1.0..=1.0`.
    rough: f32,
    /// How much of this sample's surface the punch dragged and left bright.
    burnish: f32,
    proud: bool,
}

/// A pressing's surface as heights in device pixels on a grid `step` pixels
/// apart.
struct Ground {
    heights: Vec<f32>,
    solid: Vec<bool>,
    columns: usize,
    rows: usize,
    step: f32,
    /// The tallest height: nothing above it stands in a light's way.
    ceiling: f32,
}

impl Ground {
    fn index(&self, column: isize, row: isize) -> usize {
        let column = column.clamp(0, self.columns as isize - 1) as usize;
        let row = row.clamp(0, self.rows as isize - 1) as usize;
        row * self.columns + column
    }

    fn height(&self, column: isize, row: isize) -> f32 {
        self.heights[self.index(column, row)]
    }

    /// Rise of the surface a step along `(across, down)`, taken from
    /// whichever neighbours are of the part's own metal.
    fn slope(&self, column: isize, row: isize, across: isize, down: isize) -> f32 {
        let here = self.height(column, row);
        let rise = |column, row| {
            let index = self.index(column, row);
            self.solid[index].then(|| self.heights[index] - here)
        };
        match (
            rise(column + across, row + down),
            rise(column - across, row - down),
        ) {
            (Some(ahead), Some(behind)) => 0.5 * (ahead - behind),
            (Some(ahead), None) => ahead,
            (None, Some(behind)) => -behind,
            (None, None) => 0.0,
        }
    }

    fn normal(&self, column: isize, row: isize) -> Vec3 {
        Vec3::new(
            -self.slope(column, row, 1, 0),
            -self.slope(column, row, 0, 1),
            self.step,
        )
        .normalized()
    }

    /// The share of a lamp `toward` that sees this sample past whatever
    /// stands between them.
    fn lit(&self, column: isize, row: isize, toward: Vec3) -> f32 {
        let run = toward.x.hypot(toward.y);
        let (across, down) = (toward.x / run, toward.y / run);
        let here = self.height(column, row) + 0.02;
        let mut open = 0_u8;
        for steep in [0.78_f32, 1.0, 1.3] {
            let rise = steep * self.step * toward.z / run;
            for sway in [-0.2_f32, 0.0, 0.2] {
                let mut pace = 1.0;
                let clear = loop {
                    let level = here + pace * rise;
                    if level > self.ceiling {
                        break true;
                    }
                    let over = column as f32 + (across - sway * down) * pace;
                    let up = row as f32 + (down + sway * across) * pace;
                    if self.height(over.round() as isize, up.round() as isize) > level {
                        break false;
                    }
                    pace += 1.0;
                };
                open += u8::from(clear);
            }
        }
        f32::from(open) / 9.0
    }

    /// The share of a cosine-weighted sky this sample sees past its
    /// surroundings.
    fn open(&self, column: isize, row: isize, reach: usize) -> f32 {
        const SPOKES: usize = 8;
        let here = self.height(column, row);
        let mut seen = 0.0;
        for spoke in 0..SPOKES {
            let (sin, cos) = (TAU * spoke as f32 / SPOKES as f32).sin_cos();
            let mut horizon = 0.0_f32;
            for pace in 1..=reach {
                let pace = pace as f32;
                let there = self.height(
                    column + (cos * pace).round() as isize,
                    row + (sin * pace).round() as isize,
                );
                horizon = horizon.max((there - here) / (pace * self.step));
            }
            seen += 1.0 / (1.0 + horizon * horizon);
        }
        seen / SPOKES as f32
    }
}

/// Distance of `point` within a square of half-side `half` about the origin
/// whose corners are rounded to `corner`: positive inside.
fn square(point: Vec2, half: f32, corner: f32) -> f32 {
    let past = point.abs() - Vec2::splat(half - corner);
    corner - past.max(Vec2::ZERO).length() - past.max_elem().min(0.0)
}

fn mix(from: [f32; 3], to: [f32; 3], share: f32) -> [f32; 3] {
    std::array::from_fn(|channel| from[channel] + (to[channel] - from[channel]) * share)
}

/// Smooth noise in `-1.0..=1.0` over a unit lattice.
fn grain(point: Vec2, seed: u32) -> f32 {
    let knot = |x: f32, y: f32| {
        let mut hash = seed
            ^ (x as i32 as u32).wrapping_mul(0x9e37_79b9)
            ^ (y as i32 as u32).wrapping_mul(0x85eb_ca6b);
        hash ^= hash >> 16;
        hash = hash.wrapping_mul(0x7feb_352d);
        hash ^= hash >> 15;
        (hash & 0xffff) as f32 / 32_767.5 - 1.0
    };
    let (x, y) = (point.x.floor(), point.y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(point.x - x), ease(point.y - y));
    let upper = knot(x, y) + (knot(x + 1.0, y) - knot(x, y)) * u;
    let lower = knot(x, y + 1.0) + (knot(x + 1.0, y + 1.0) - knot(x, y + 1.0)) * u;
    upper + (lower - upper) * v
}

/// The relief of a full tooth at `point`, in `-1.0..=1.0`: long scratches
/// along the lay, or pits where there is none.
fn scratches(point: Vec2, lay: Lay) -> f32 {
    let [along, across] = match lay {
        Lay::Tumbled => {
            return 0.6 * grain(point / LAY_PITCH, 0x51ed)
                + 0.4 * grain(point / (0.45 * LAY_PITCH), 0x2f0b);
        }
        Lay::Across => [point.x, point.y],
        Lay::Down => [point.y, point.x],
    };
    0.45 * grain(vec2(along / LAY_RUN, across / LAY_PITCH), 0x51ed)
        + 0.35
            * grain(
                vec2(along / (0.6 * LAY_RUN), across / (0.45 * LAY_PITCH)),
                0x2f0b,
            )
        + 0.20
            * grain(
                vec2(along / (1.7 * LAY_RUN), across / (2.2 * LAY_PITCH)),
                0x9c41,
            )
}

/// One part to press: the blank, the mark punched into its crown, the
/// brass, finish and light it is made and seen in, and the metal of
/// whatever casing it stands in.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Pressing {
    pub(crate) blank: Blank,
    pub(crate) mark: Option<Mark>,
    pub(crate) stock: Candidate,
    pub(crate) casing: optics::Charge,
}

/// A pressing resolved to device pixels, and where its raster begins
/// relative to the pixel holding the pressing's centre.
struct Impression {
    size: [usize; 2],
    pixels: Vec<Color32>,
    min: Vec2,
}

impl Pressing {
    /// Resolve at `scale` device pixels per point, the pressing's centre
    /// lying `phase` of a pixel into its pixel.
    fn impress(self, scale: f32, phase: Vec2) -> Impression {
        let reach = self.blank.half() * scale;
        let (min, max) = ((phase - reach).floor(), (phase + reach).ceil());
        let size = [(max.x - min.x) as usize, (max.y - min.y) as usize];
        let fine = ((4.0 / scale).round() as usize).clamp(2, 4);
        let (columns, rows) = (size[0] * fine, size[1] * fine);
        let step = 1.0 / fine as f32;
        let Candidate { finish, rig, .. } = self.stock;
        let cut = self
            .mark
            .and_then(|mark| Cut::new(mark, self.blank, scale, phase));
        let tooth = LAY_RISE * share(finish.tooth);
        let wave = WAVE_RISE * share(finish.waviness);
        // No two faces a hand has dressed undulate alike.
        let seed = self.mark.map_or(0x7f4a, |mark| mark.glyph as u32);

        let mut samples = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            for column in 0..columns {
                let place = min + vec2(column as f32 + 0.5, row as f32 + 0.5) * step;
                let point = (place - phase) / scale;
                let Site {
                    mut height,
                    matter,
                    edge,
                } = self.blank.site(point);
                let (mut sunk, mut rough, mut burnish, mut proud) = (0.0, 0.0, 0.0, false);
                if matter == Matter::Dressed {
                    if let Some(cut) = cut.as_ref().filter(|cut| cut.reaches(point)) {
                        let (inside, land) = cut.inside(point);
                        let section = cut.section;
                        let sink = section.sink(inside);
                        sunk = sink / section.depth.max(1e-4);
                        burnish = 1.0 - smoothstep(0.0, cut.drag, -inside);
                        proud = land;
                        rough = 0.5 * grain(point / GRAIN_PITCH, seed)
                            + 0.33 * grain(point / (0.45 * GRAIN_PITCH), !seed)
                            + 0.17 * grain(point / (0.2 * GRAIN_PITCH), seed.rotate_left(16));
                        let bed = smoothstep(0.82, 1.0, sunk);
                        height -= sink + GRAIN_RISE.min(0.2 * section.depth) * bed * rough;
                        if cut.field.is_none() {
                            height += hundredths(cut.mark.punch.upset)
                                * (inside.min(0.0) / UPSET_RUN).exp()
                                * (1.0 - sunk);
                        }
                    }
                    height += tooth * (1.0 - sunk) * scratches(point, finish.lay);
                    height += wave
                        * (0.7 * grain(point / WAVE_PITCH, seed ^ 0x77)
                            + 0.3 * grain(point / (0.45 * WAVE_PITCH), seed ^ 0x1234));
                }
                samples.push(Sample {
                    height: height * scale,
                    matter,
                    edge,
                    sunk,
                    rough,
                    burnish,
                    proud,
                });
            }
        }
        let solid = |sample: &Sample| !matches!(sample.matter, Matter::Absent | Matter::Abyss);
        let ground = Ground {
            heights: samples.iter().map(|sample| sample.height).collect(),
            solid: samples.iter().map(solid).collect(),
            columns,
            rows,
            step,
            ceiling: samples
                .iter()
                .filter(|sample| solid(sample))
                .fold(0.0, |ceiling, sample| ceiling.max(sample.height)),
        };

        let room = optics::room_irradiance(rig);
        let crown = optics::brass(EYE, self.stock, Sky::OPEN);
        let floor = self
            .mark
            .map(|mark| (mark.floor, share(mark.punch.blacking)));
        let wipe = cut.as_ref().map_or(0.0, |cut| cut.wipe);
        let casing = Candidate {
            charge: self.casing,
            ..self.stock
        };
        let burnished = Candidate {
            finish: optics::Finish {
                tooth: 0,
                polish: finish.polish.max(BURNISH),
                ..finish
            },
            ..self.stock
        };
        let pigment = |paint: Color32| {
            let [r, g, b, _] = paint.to_array();
            [r, g, b].map(optics::srgb_to_linear)
        };
        let sky_reach = ((1.5 * scale / step).ceil() as usize).clamp(3, 12);

        let mut pixels = Vec::with_capacity(size[0] * size[1]);
        for y in 0..size[1] {
            for x in 0..size[0] {
                let mut light = [0.0_f32; 3];
                let mut owned = 0_u32;
                for row in y * fine..(y + 1) * fine {
                    for column in x * fine..(x + 1) * fine {
                        let sample = samples[row * columns + column];
                        match sample.matter {
                            Matter::Absent => continue,
                            Matter::Abyss => {
                                owned += 1;
                                continue;
                            }
                            Matter::Casing | Matter::Stock | Matter::Dressed => {}
                        }
                        let (column, row) = (column as isize, row as isize);
                        let normal = ground.normal(column, row);
                        let open = ground.open(column, row, sky_reach);
                        let lamp = |toward, strength: u8| {
                            if strength == 0 {
                                0.0
                            } else {
                                ground.lit(column, row, toward)
                            }
                        };
                        let sky = Sky {
                            open,
                            key: lamp(optics::key(), rig.key),
                            rake: lamp(optics::rake(), rig.rake),
                            mirror: open * open,
                        };
                        let matte = |albedo: [f32; 3]| -> [f32; 3] {
                            let lamps = optics::lamp_irradiance(normal, rig, sky);
                            std::array::from_fn(|channel| {
                                albedo[channel]
                                    * (room[channel] * open
                                        + lamps
                                        + BOUNCE * crown[channel] * (1.0 - open))
                            })
                        };
                        // Handling keeps edges and proud metal bright, and a
                        // punch drags bright metal down through the oxide:
                        // patina holds only in the middle of a face.
                        let (exposure, held) = match sample.matter {
                            Matter::Casing => (CASING_EXPOSURE, 1.0),
                            Matter::Dressed if sample.proud => (LAND_POLISH, 0.0),
                            Matter::Dressed => (
                                1.0,
                                smoothstep(0.0, WEAR, sample.edge) * (1.0 - sample.burnish),
                            ),
                            Matter::Stock | Matter::Absent | Matter::Abyss => (1.0, 0.0),
                        };
                        let film = share(finish.patina) * held;
                        let stock = if sample.matter == Matter::Casing {
                            casing
                        } else {
                            self.stock
                        };
                        let mut metal = optics::brass(normal, stock, sky);
                        if sample.burnish > 0.0 {
                            metal =
                                mix(metal, optics::brass(normal, burnished, sky), sample.burnish);
                        }
                        let mut face: [f32; 3] = std::array::from_fn(|channel| {
                            metal[channel] * exposure * (1.0 + (PATINA[channel] - 1.0) * film)
                        });
                        if let Some((floor, blacking)) = floor.filter(|_| sample.sunk > 0.0) {
                            let bed = smoothstep(0.82, 1.0, sample.sunk);
                            let lodged = blacking
                                * smoothstep(wipe, wipe + 0.3, sample.sunk)
                                * (1.0 - BLACKING_BREAK * bed * (0.5 + 0.5 * sample.rough));
                            face = mix(face, matte(BLACKING), lodged);
                            match floor {
                                Floor::Bare => {}
                                Floor::Void => {
                                    face = mix(face, [0.0; 3], smoothstep(0.30, 0.65, sample.sunk));
                                }
                                Floor::Danger | Floor::Love => {
                                    let paint = pigment(if floor == Floor::Danger {
                                        DANGER_PAINT
                                    } else {
                                        LOVE_PAINT
                                    });
                                    // Ink wets the wall nearly to its lip,
                                    // bridges the floor's valleys and thins
                                    // over its peaks.
                                    let thin = smoothstep(0.35, 0.8, sample.rough);
                                    let cover =
                                        smoothstep(0.12, 0.40, sample.sunk) * (1.0 - 0.7 * thin);
                                    let point = vec2(column as f32, row as f32) * (step / scale);
                                    let weave = 1.0
                                        + 0.07
                                            * (TAU * point.x / WEAVE_PITCH).sin()
                                            * (TAU * point.y / WEAVE_PITCH).sin();
                                    let body = (0.80 + 0.20 * (1.0 - thin)) * weave;
                                    face = mix(
                                        face,
                                        matte(paint.map(|channel| channel * body)),
                                        cover,
                                    );
                                }
                            }
                        }
                        let display = optics::develop(face, rig);
                        for channel in 0..3 {
                            light[channel] += display[channel];
                        }
                        owned += 1;
                    }
                }
                pixels.push(if owned > 0 {
                    let [r, g, b] =
                        light.map(|channel| optics::linear_to_srgb(channel / owned as f32));
                    let cover = (owned as f32 / (fine * fine) as f32 * 255.0).round() as u8;
                    Color32::from_rgba_unmultiplied(r, g, b, cover)
                } else {
                    Color32::TRANSPARENT
                });
            }
        }
        Impression { size, pixels, min }
    }
}

#[derive(Clone)]
struct Coin {
    texture: TextureHandle,
    min: Vec2,
    size: Vec2,
}

/// The pressing last resolved for one place on the bench.
struct Berth {
    pressing: Pressing,
    coin: Coin,
    seen: u64,
}

/// Every berth filled so far, each kept as a texture, and how many pressings
/// the present frame has resolved.
#[derive(Default)]
struct Mint {
    berths: HashMap<(egui::Id, u32, [u8; 2]), Berth>,
    frame: u64,
    pressed: u8,
}

/// Paint `pressing` centred on `centre` in the berth `berth` names, device
/// pixel for device pixel, or every pixel `loupe` wide. A berth whose
/// pressing has changed shows the one it holds until its turn at the press
/// comes round.
pub(crate) fn paint(
    painter: &egui::Painter,
    clip: Rect,
    centre: Pos2,
    berth: egui::Id,
    pressing: Pressing,
    loupe: f32,
) {
    let scale = painter.pixels_per_point();
    let place = centre.to_vec2() * scale;
    let whole = place.floor();
    let phase = ((place - whole) * 8.0).round();
    let key = (berth, scale.to_bits(), [phase.x as u8, phase.y as u8]);
    // The mint is taken out of the context before it is used: pressing loads
    // a texture, which needs the context in turn.
    let mint = painter.ctx().data_mut(|data| {
        data.get_temp_mut_or_default::<Arc<Mutex<Mint>>>(egui::Id::new("brass relief mint"))
            .clone()
    });
    let mut mint = mint.lock();
    let frame = painter.ctx().cumulative_frame_nr();
    if mint.frame != frame {
        mint.frame = frame;
        mint.pressed = 0;
        // A bench the eye has left gives its berths up.
        if mint.berths.len() > 1024 {
            mint.berths.retain(|_, berth| berth.seen + 1 >= frame);
        }
    }
    if mint
        .berths
        .get(&key)
        .is_none_or(|held| held.pressing != pressing)
    {
        // A bench of pressings is resolved across a few frames, never in one.
        if mint.pressed == PRESSINGS_PER_FRAME {
            painter.ctx().request_repaint();
        } else {
            mint.pressed += 1;
            let impression = pressing.impress(scale, phase / 8.0);
            let coin = Coin {
                min: impression.min,
                size: vec2(impression.size[0] as f32, impression.size[1] as f32),
                texture: painter.ctx().load_texture(
                    "brass pressing",
                    ColorImage::new(impression.size, impression.pixels),
                    TextureOptions::NEAREST,
                ),
            };
            let _stale = mint.berths.insert(
                key,
                Berth {
                    pressing,
                    coin,
                    seen: frame,
                },
            );
        }
    }
    if let Some(held) = mint.berths.get_mut(&key) {
        held.seen = frame;
        let corner = (whole + held.coin.min) / scale - centre.to_vec2();
        let _pressing = painter.with_clip_rect(clip).image(
            held.coin.texture.id(),
            Rect::from_min_size(centre + corner * loupe, held.coin.size * (loupe / scale)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fitting exists to put every straight edge of a mark on a pixel edge,
    /// whatever raster the mark falls on and wherever on it.
    #[test]
    fn fitted_runs_stand_on_pixel_edges() {
        let swell = 0.06;
        for scale in [1.0, 1.25, 2.0] {
            for phase in [0.0, 0.375, 0.5] {
                let mut outline = Outline::cut('✚', 11.0).unwrap();
                outline.fit(scale, Vec2::splat(phase), swell);
                for axis in 0..2 {
                    let runs = outline.runs(axis, scale, phase);
                    assert!(runs.len() >= 4, "the cross lost edges across axis {axis}");
                    for run in runs {
                        let lean = if run.leading { -swell } else { swell };
                        let edge = run.at + lean * scale;
                        assert!(
                            (edge - edge.round()).abs() < 1e-2,
                            "at {scale} px/pt, phase {phase}: axis {axis} has an edge at {edge}"
                        );
                    }
                }
            }
        }
    }
}
