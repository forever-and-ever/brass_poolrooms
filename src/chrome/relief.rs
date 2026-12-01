//! A die-sunk mark struck as real relief.
//!
//! The typeface's outline becomes a recess punched into the crown: a rolled
//! lip, a drafted wall, a coved toe and a rough floor. Every device pixel is
//! resolved from samples of that surface, each lit by the key, shadowed by
//! the wall above it, closed in by the cavity around it and soiled where
//! oxide lodges. Every dimension is in points and nothing is authored in
//! pixels, so a finer raster shows more of the same object and a coarser one
//! less of it.

use std::{collections::HashMap, f32::consts::TAU, sync::Arc};

use brass_foundry::Vec3;
use egui::{
    Color32, ColorImage, Pos2, Rect, TextureHandle, TextureOptions, Vec2, mutex::Mutex, pos2, vec2,
};

use super::foundry::{
    DANGER_PAINT, LOVE_PAINT, SootKeyline, StudyFloor,
    optics::{self, Candidate, Sky, smoothstep},
};

/// Irradiance of the key on a face turned squarely to it, in the units the
/// room's sky is measured in.
const KEY_IRRADIANCE: f32 = 0.58;
/// How bright the cavity's own brass stands in for the sky it hides.
const BOUNCE: f32 = 0.6;
/// A mark whose mean stroke would fall below this many device pixels is cut
/// wider, as a typeface is for a small optical size. A proud stroke has only
/// its own brightness to be read by and is held wider than a sunk one.
const LEAST_STROKE: f32 = 1.5;
const LEAST_LAND: f32 = 1.75;
/// The share of a stroke's half-width its wall and cove may take. The rest
/// is floor, which carries the mark's tone at every size.
const WALL_SHARE: f32 = 0.5;
/// Pitch of the floor's coarsest grain and its rise, in points. Two finer
/// octaves ride on it: a raster too coarse for those still shows this one.
const GRAIN_PITCH: f32 = 2.4;
const GRAIN_RISE: f32 = 0.16;
/// Pitch of the screen an enamel was pulled through, in points.
const WEAVE_PITCH: f32 = 0.7;
/// How much of a full-depth recess the oxide holds, and how much of that the
/// floor's high grain has shed. A shallower strike is a narrower crevice: the
/// buffing wheel reaches less of it, and it keeps more oxide and a blacker
/// one.
const OXIDE_HOLD: f32 = 0.86;
const OXIDE_BREAK: f32 = 0.14;
/// Corner radius of a cameo's field, in points.
const FIELD_CORNER: f32 = 1.4;
/// How much brighter than the crown a proud mark is buffed.
const LAND_POLISH: f32 = 1.3;
/// Impressions struck in one frame before the rest wait for the next.
const STRIKES_PER_FRAME: u8 = 8;
/// Segments a curve of the outline is flattened into.
const CURVE_STEPS: usize = 10;

/// The cross-section a radiused punch leaves, in points and radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Punch {
    /// Floor below the crown.
    depth: f32,
    /// Radius the crown's edge rolls over at.
    lip: f32,
    /// Radius the wall meets the floor at.
    cove: f32,
    /// Slope of the wall from the crown's plane.
    draft: f32,
}

impl Punch {
    pub(crate) const RADIUSED: Self = Self {
        depth: 1.0,
        lip: 0.16,
        cove: 0.55,
        draft: 1.308_997,
    };

    /// Horizontal runs of the lip, the wall and the cove.
    fn runs(self) -> [f32; 3] {
        let (sin, cos) = self.draft.sin_cos();
        let wall_drop = (self.depth - (self.lip + self.cove) * (1.0 - cos)).max(0.0);
        [self.lip * sin, wall_drop * cos / sin, self.cove * sin]
    }

    /// The same punch ground down in proportion until a stroke of half-width
    /// `half` keeps its floor: a fine line is struck shallower than a broad
    /// one.
    fn fitted(self, half: f32) -> Self {
        let [_, wall, cove] = self.runs();
        let fit = (WALL_SHARE * half / (wall + cove)).min(1.0);
        Self {
            depth: self.depth * fit,
            lip: self.lip * fit,
            cove: self.cove * fit,
            draft: self.draft,
        }
    }

    /// Depth below the crown, `inside` points within the outline.
    fn sink(self, inside: f32) -> f32 {
        let [lip_run, wall_run, cove_run] = self.runs();
        let (sin, cos) = self.draft.sin_cos();
        let along = inside + lip_run;
        if along <= 0.0 {
            0.0
        } else if along < lip_run {
            self.lip - (self.lip * self.lip - along * along).sqrt()
        } else if along < lip_run + wall_run {
            self.lip * (1.0 - cos) + (along - lip_run) * sin / cos
        } else if along < lip_run + wall_run + cove_run {
            let short = lip_run + wall_run + cove_run - along;
            self.depth - (self.cove - (self.cove * self.cove - short * short).sqrt())
        } else {
            self.depth
        }
    }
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

/// A glyph's outline in points about the centre of its ink, y down.
struct Outline {
    segments: Vec<[Vec2; 2]>,
    area: f32,
    perimeter: f32,
    half_extent: Vec2,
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
        let segments = tracer
            .segments
            .into_iter()
            .map(|ends| ends.map(place))
            .collect::<Vec<_>>();
        let (area, perimeter) = segments
            .iter()
            .fold((0.0, 0.0), |(area, perimeter), [a, b]| {
                (
                    area + 0.5 * (a.x * b.y - a.y * b.x),
                    perimeter + (*b - *a).length(),
                )
            });
        Some(Self {
            segments,
            area: f32::abs(area),
            perimeter,
            half_extent: vec2(right - left, high - low) * (0.5 * scale),
        })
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
}

/// The struck surface as heights in device pixels on a grid `step` pixels
/// apart: zero on the crown, negative below it.
struct Ground {
    heights: Vec<f32>,
    columns: usize,
    rows: usize,
    step: f32,
}

impl Ground {
    fn height(&self, column: isize, row: isize) -> f32 {
        let column = column.clamp(0, self.columns as isize - 1) as usize;
        let row = row.clamp(0, self.rows as isize - 1) as usize;
        self.heights[row * self.columns + column]
    }

    fn normal(&self, column: isize, row: isize) -> Vec3 {
        let across = self.height(column + 1, row) - self.height(column - 1, row);
        let down = self.height(column, row + 1) - self.height(column, row - 1);
        Vec3::new(-across, -down, 2.0 * self.step).normalized()
    }

    /// The share of the key's card that sees this sample over the wall
    /// up-screen of it.
    fn lit(&self, column: isize, row: isize, reach: usize) -> f32 {
        let here = self.height(column, row) + 0.02;
        let mut open = 0_u8;
        for rise in [1.35_f32, 1.732, 2.25] {
            for sway in [-0.2_f32, 0.0, 0.2] {
                let clear = (1..=reach).all(|pace| {
                    let pace = pace as f32;
                    let over = (column as f32 + sway * pace).round() as isize;
                    self.height(over, row - pace as isize) <= here + pace * self.step * rise
                });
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

/// Which side of a mark's outline the punch sinks.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Relief {
    /// The mark is sunk into the crown.
    Intaglio,
    /// A square field of this side, in points, is sunk around the mark, which
    /// stands proud at the crown's height.
    Cameo { field: f32 },
}

/// One mark to strike: a glyph of the production typeface whose ink spans
/// `extent` points, which side of it sinks, the floor left there, the brass
/// it is struck into and the oxide lodged in it.
#[derive(Clone, Copy)]
pub(crate) struct Strike {
    pub(crate) glyph: char,
    pub(crate) extent: f32,
    pub(crate) relief: Relief,
    pub(crate) floor: StudyFloor,
    pub(crate) stock: Candidate,
    pub(crate) soot: SootKeyline,
}

/// A struck mark resolved to device pixels, and where its raster begins
/// relative to the pixel holding the mark's centre.
struct Impression {
    size: [usize; 2],
    pixels: Vec<Color32>,
    min: Vec2,
}

impl Strike {
    /// Strike at `scale` device pixels per point, the mark's centre lying
    /// `phase` of a pixel into its pixel.
    fn impress(self, scale: f32, phase: Vec2) -> Option<Impression> {
        let outline = Outline::cut(self.glyph, self.extent)?;
        // Half the mean width of a stroke is its area over its perimeter.
        let stroke = outline.area / outline.perimeter;
        let least = match self.relief {
            Relief::Intaglio => LEAST_STROKE,
            Relief::Cameo { .. } => LEAST_LAND,
        };
        let swell = (0.5 * least / scale - stroke).clamp(0.0, 0.5 * stroke);
        let (half, bound) = match self.relief {
            Relief::Intaglio => (stroke + swell, outline.half_extent + Vec2::splat(swell)),
            Relief::Cameo { field } => (
                (field * field - outline.area) / (4.0 * field + outline.perimeter),
                Vec2::splat(0.5 * field),
            ),
        };
        let punch = Punch::RADIUSED.fitted(half);
        let fit = punch.depth / Punch::RADIUSED.depth;
        let [lip_run, ..] = punch.runs();
        let reach = (bound + Vec2::splat(lip_run + 0.5)) * scale;
        let (min, max) = ((phase - reach).floor(), (phase + reach).ceil());
        let size = [(max.x - min.x) as usize, (max.y - min.y) as usize];
        let fine = ((6.0 / scale).round() as usize).clamp(2, 6);
        let (columns, rows) = (size[0] * fine, size[1] * fine);
        let step = 1.0 / fine as f32;
        let seed = self.glyph as u32;

        let mut insides = Vec::with_capacity(columns * rows);
        let mut prouds = Vec::with_capacity(columns * rows);
        let mut roughs = Vec::with_capacity(columns * rows);
        let mut heights = Vec::with_capacity(columns * rows);
        let rise = GRAIN_RISE.min(0.2 * punch.depth);
        for row in 0..rows {
            for column in 0..columns {
                let sample = min + vec2(column as f32 + 0.5, row as f32 + 0.5) * step;
                let point = (sample - phase) / scale;
                let mark = outline.inside(point) + swell;
                let inside = match self.relief {
                    Relief::Intaglio => mark,
                    Relief::Cameo { field } => square(point, 0.5 * field, FIELD_CORNER).min(-mark),
                };
                let rough = 0.5 * grain(point / GRAIN_PITCH, seed)
                    + 0.33 * grain(point / (0.45 * GRAIN_PITCH), !seed)
                    + 0.17 * grain(point / (0.2 * GRAIN_PITCH), seed.rotate_left(16));
                let sunk = punch.sink(inside);
                let bed = smoothstep(0.82, 1.0, sunk / punch.depth);
                insides.push(inside);
                prouds.push(self.relief != Relief::Intaglio && mark > 0.0);
                roughs.push(rough);
                heights.push(-(sunk + rise * bed * rough) * scale);
            }
        }
        let ground = Ground {
            heights,
            columns,
            rows,
            step,
        };

        let eye = Vec3::new(0.0, 0.0, 1.0);
        let room = optics::room_irradiance(self.stock.room);
        let crown = optics::brass(eye, eye, self.stock, Sky::OPEN);
        let land = optics::develop(crown.map(|channel| channel * LAND_POLISH), 1.0);
        let tone = optics::srgb_to_linear(self.soot.srgb());
        // Liver-of-sulphur brown, deepening to black as the tone falls.
        let soot = [1.0, 0.72, 0.42].map(|warmth| warmth * (0.02 + 6.0 * tone) * fit);
        let hold = OXIDE_HOLD + (0.98 - OXIDE_HOLD) * (1.0 - fit);
        let lodge = 0.24 - 0.22 * ((self.soot.width_pixels() - 0.5) / 0.75).clamp(0.0, 1.0);
        let pigment = match self.floor {
            StudyFloor::Bright | StudyFloor::Void => None,
            StudyFloor::Danger(_) => Some(DANGER_PAINT),
            StudyFloor::Love(_) => Some(LOVE_PAINT),
        }
        .map(|paint| {
            let [r, g, b, _] = paint.to_array();
            [r, g, b].map(optics::srgb_to_linear)
        });
        let shadow_reach = (punch.depth * scale / (1.35 * step)).ceil() as usize + 1;
        let sky_reach = ((1.6 * punch.depth * scale / step).ceil() as usize).clamp(2, 16);

        let mut pixels = Vec::with_capacity(size[0] * size[1]);
        for y in 0..size[1] {
            for x in 0..size[0] {
                let mut light = [0.0_f32; 3];
                let mut owned = 0.0_f32;
                for row in y * fine..(y + 1) * fine {
                    for column in x * fine..(x + 1) * fine {
                        let inside = insides[row * columns + column];
                        let proud = prouds[row * columns + column];
                        if inside <= -lip_run {
                            if proud {
                                for channel in 0..3 {
                                    light[channel] += land[channel];
                                }
                                owned += 1.0;
                            }
                            continue;
                        }
                        let rough = roughs[row * columns + column];
                        let (column, row) = (column as isize, row as isize);
                        let depth = -ground.height(column, row) / (punch.depth * scale);
                        let normal = ground.normal(column, row);
                        let lit = ground.lit(column, row, shadow_reach);
                        let open = ground.open(column, row, sky_reach);
                        let facing = normal.dot(optics::key()).max(0.0);
                        let matte = |albedo: [f32; 3]| -> [f32; 3] {
                            std::array::from_fn(|channel| {
                                albedo[channel]
                                    * (room[channel] * open
                                        + KEY_IRRADIANCE * facing * lit
                                        + BOUNCE * crown[channel] * (1.0 - open))
                            })
                        };
                        let sky = Sky {
                            ambient: open,
                            key: lit,
                            mirror: open * open,
                        };
                        let polish = if proud { LAND_POLISH } else { 1.0 };
                        let metal = optics::brass(normal, eye, self.stock, sky)
                            .map(|channel| channel * polish);
                        let bed = smoothstep(0.82, 1.0, depth);
                        let oxide = hold
                            * smoothstep(lodge, lodge + 0.35, depth)
                            * (1.0 - OXIDE_BREAK * bed * (0.5 + 0.5 * rough));
                        let mut face = mix(metal, matte(soot), oxide);
                        match (self.floor, pigment) {
                            (StudyFloor::Void, _) => {
                                face = mix(face, [0.0; 3], smoothstep(0.30, 0.65, depth));
                            }
                            (_, Some(pigment)) => {
                                // Ink wets the wall nearly to its lip,
                                // bridges the floor's valleys and thins
                                // over its peaks.
                                let thin = smoothstep(0.35, 0.8, rough);
                                let cover = smoothstep(0.12, 0.40, depth) * (1.0 - 0.7 * thin);
                                let point = vec2(column as f32, row as f32) * (step / scale);
                                let weave = 1.0
                                    + 0.07
                                        * (TAU * point.x / WEAVE_PITCH).sin()
                                        * (TAU * point.y / WEAVE_PITCH).sin();
                                let body = (0.80 + 0.20 * (1.0 - thin)) * weave;
                                face =
                                    mix(face, matte(pigment.map(|channel| channel * body)), cover);
                            }
                            (_, None) => {}
                        }
                        let own = if inside >= 0.0 || proud {
                            1.0
                        } else {
                            smoothstep(-lip_run, -0.25 * lip_run, inside)
                        };
                        let display = optics::develop(face, 1.0);
                        for channel in 0..3 {
                            light[channel] += display[channel] * own;
                        }
                        owned += own;
                    }
                }
                pixels.push(if owned > 0.0 {
                    let [r, g, b] = light.map(|channel| optics::linear_to_srgb(channel / owned));
                    let cover = (owned / (fine * fine) as f32 * 255.0).round() as u8;
                    Color32::from_rgba_unmultiplied(r, g, b, cover)
                } else {
                    Color32::TRANSPARENT
                });
            }
        }
        Some(Impression { size, pixels, min })
    }
}

/// What tells one impression from another.
type Die = (
    char,
    u32,
    (u8, u32),
    (u8, u32),
    Candidate,
    (u32, u8),
    u32,
    [u8; 2],
);

#[derive(Clone)]
struct Coin {
    texture: TextureHandle,
    min: Vec2,
    size: Vec2,
}

/// Every impression struck so far, each kept as a texture, and how many the
/// present frame has struck.
#[derive(Default)]
struct Mint {
    coins: HashMap<Die, Option<Coin>>,
    frame: u64,
    struck: u8,
}

/// Paint `strike` centred on `centre`, device pixel for device pixel.
pub(crate) fn paint(painter: &egui::Painter, clip: Rect, centre: Pos2, strike: Strike) {
    let scale = painter.pixels_per_point();
    let place = centre.to_vec2() * scale;
    let whole = place.floor();
    let phase = ((place - whole) * 8.0).round();
    let floor = match strike.floor {
        StudyFloor::Bright => (0, 0),
        StudyFloor::Void => (1, 0),
        StudyFloor::Danger(seed) => (2, seed),
        StudyFloor::Love(seed) => (3, seed),
    };
    let relief = match strike.relief {
        Relief::Intaglio => (0, 0),
        Relief::Cameo { field } => (1, field.to_bits()),
    };
    let die = (
        strike.glyph,
        strike.extent.to_bits(),
        relief,
        floor,
        strike.stock,
        (strike.soot.width_pixels().to_bits(), strike.soot.srgb()),
        scale.to_bits(),
        [phase.x as u8, phase.y as u8],
    );
    // The mint is taken out of the context before it is used: striking loads
    // a texture, which needs the context in turn.
    let mint = painter.ctx().data_mut(|data| {
        data.get_temp_mut_or_default::<Arc<Mutex<Mint>>>(egui::Id::new("brass relief mint"))
            .clone()
    });
    let mut mint = mint.lock();
    let frame = painter.ctx().cumulative_frame_nr();
    if mint.frame != frame {
        mint.frame = frame;
        mint.struck = 0;
    }
    if !mint.coins.contains_key(&die) {
        // A bench of marks is struck across a few frames, never in one.
        if mint.struck == STRIKES_PER_FRAME {
            painter.ctx().request_repaint();
            return;
        }
        mint.struck += 1;
        let coin = strike.impress(scale, phase / 8.0).map(|impression| Coin {
            min: impression.min,
            size: vec2(impression.size[0] as f32, impression.size[1] as f32),
            texture: painter.ctx().load_texture(
                "brass relief",
                ColorImage::new(impression.size, impression.pixels),
                TextureOptions::NEAREST,
            ),
        });
        let _absent = mint.coins.insert(die, coin);
    }
    if let Some(Some(coin)) = mint.coins.get(&die) {
        let _mark = painter.with_clip_rect(clip).image(
            coin.texture.id(),
            Rect::from_min_size(((whole + coin.min) / scale).to_pos2(), coin.size / scale),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}
