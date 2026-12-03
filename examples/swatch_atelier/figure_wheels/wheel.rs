//! The figure wheel as it is seen: a bronze wheel on an axle that lies across
//! the panel behind it, its face stamped with a figure at every quantum of
//! its range and hatched in caution enamel past either end, turning under a
//! crystal bedded in the lining of its window.
//!
//! The face stands below the surface its window is cut through, so it takes
//! the light at its crown and loses it as it falls away above and below:
//! the figure at the crown is the one that is read, and its neighbours come
//! up out of the dark as the wheel turns.

use std::f32::consts::FRAC_PI_2;

use brass_foundry::{Model, Vec3, Vertex};
use brass_poolrooms::{
    chrome::TypeRole,
    egui::{self, Color32, FontId, Mesh, Painter, Pos2, Shape, epaint, pos2, vec2},
};

use super::reel::{PITCH, Sight};
use crate::swatch_atelier::{
    forge::{ForgeBatch, plate},
    materials::{Material, finish, ink},
    selectors::runner::optics::{AIR, Crystal, SAPPHIRE, WATER},
};

/// Radius of the wheel's face, the depth of its crown beneath the surface
/// its window is cut through, and so the depth of its axle.
pub const RADIUS: f32 = 17.0;
const SUNK: f32 = 0.8;
pub const AXLE: f32 = RADIUS + SUNK;
/// Daylight between either cheek of the wheel and the lining of its window.
const CHEEK: f32 = 1.0;
/// The depth beneath the surface that no light reaches.
const FATHOM: f32 = 12.0;
/// Width of one caution band, and of the soot between two. The line pitch
/// is a whole number of pairs.
const BAND: f32 = PITCH / 4.0;
/// The longest arc of the face drawn flat.
const STRIDE: f32 = 1.0;
/// The crystal: the depth of its table beneath the surface, the plan width
/// of the bevel ground round it, the fall of that bevel, and its thickness.
/// The bevel leans as the key light's mirror image does, so the one that
/// faces the light returns it to the eye.
const TABLE: f32 = 0.3;
const BEVEL: f32 = 0.8;
const FALL: f32 = 0.21;
const THICK: f32 = 1.2;

/// The point of the face `arc` below the crown.
fn skin(x: f32, arc: f32) -> Vertex {
    let (sine, cosine) = (arc / RADIUS).sin_cos();
    Vertex::new(
        Vec3::new(x, RADIUS * sine, RADIUS * cosine - AXLE),
        Vec3::new(0.0, sine, cosine),
    )
}

/// The band of the face between two arcs, as wide at each arc as `flanks`
/// has it.
fn band(model: &mut Model, [from, to]: [f32; 2], flanks: impl Fn(f32) -> [f32; 2]) {
    let strides = ((to - from) / STRIDE).ceil().max(0.0) as usize;
    for stride in 0..strides {
        let [near, far] =
            [stride, stride + 1].map(|stride| from + (to - from) * stride as f32 / strides as f32);
        let ([left, right], [far_left, far_right]) = (flanks(near), flanks(far));
        if right > left || far_right > far_left {
            model.quad([
                skin(left, near),
                skin(right, near),
                skin(far_right, far),
                skin(far_left, far),
            ]);
        }
    }
}

/// The face as a window of half-size `half` shows it: its bronze where it is
/// stamped, the soot it is flooded with past either end of its range, and
/// the caution bands laid aslant across the soot.
fn face([wide, tall]: [f32; 2], stamped: [f32; 2]) -> [Model; 3] {
    let span = span(tall);
    let [low, high] = stamped.map(|arc| arc.clamp(-span, span));
    let [mut bronze, mut soot, mut caution] = [(); 3].map(|()| Model::default());
    let whole = |_| [-wide, wide];
    band(&mut bronze, [low, high], whole);
    for (edge, reach) in [(low, [-span, low]), (high, [high, span])] {
        band(&mut soot, reach, whole);
        // Each band climbs to the right, a point across for a point of arc.
        let lean = |arc: f32| edge - arc;
        let pair = 2.0 * BAND;
        let [first, last] = [
            (-wide - BAND - lean(reach[0]).max(lean(reach[1]))) / pair,
            (wide - lean(reach[0]).min(lean(reach[1]))) / pair,
        ];
        for stripe in first.floor() as i32..=last.ceil() as i32 {
            let left = stripe as f32 * pair;
            band(&mut caution, reach, |arc| {
                [left, left + BAND].map(|flank| (flank + lean(arc)).clamp(-wide, wide))
            });
        }
    }
    [bronze, soot, caution]
}

/// The arc of the face a window `tall` in half-height shows either side of
/// the crown.
pub fn span(tall: f32) -> f32 {
    RADIUS * (tall / RADIUS).min(1.0).asin()
}

/// Forge the face into the window of half-size `half` about the batch's
/// origin, clear of the lining at either cheek.
pub fn forge(batch: &mut ForgeBatch, [wide, tall]: [f32; 2], sight: &Sight) {
    let [bronze, soot, caution] = face([wide - CHEEK, tall], sight.stamped);
    batch.sink(&bronze, finish::MACHINED, FATHOM);
    batch.sink(&soot, finish::SOOT, FATHOM);
    batch.sink(&caution, finish::CAUTION, FATHOM);
}

/// Bed the crystal in an opening of half-size `half` about the batch's
/// origin. It is the runner's sapphire, which still mirrors the key light
/// under water.
pub fn glaze(batch: &mut ForgeBatch, [wide, tall]: [f32; 2], wet: bool) {
    let crystal = Crystal {
        index: SAPPHIRE / if wet { WATER } else { AIR },
        seat: -TABLE - THICK,
    };
    batch.forge(
        &plate(
            &[[-wide, -tall], [wide, -tall], [wide, tall], [-wide, tall]],
            [0.0; 2],
            [-TABLE - FALL, -TABLE],
            BEVEL,
        ),
        Material::Crystal {
            seat: crystal.seat,
            mirror: crystal.mirror(),
        },
    );
}

/// The punches a wheel's figures are struck with: their type at a
/// magnification, where the middle of a figure stands in its row, and the
/// size of the atlas the type is cut from.
pub struct Punch {
    font: FontId,
    scale: f32,
    middle: f32,
    atlas: [f32; 2],
}

impl Punch {
    pub fn cut(ui: &egui::Ui, scale: f32) -> Self {
        let mut font = TypeRole::Label.monospace(ui.style());
        font.size *= scale;
        let nought = ui
            .painter()
            .layout_no_wrap("0".to_owned(), font.clone(), ink::STAMP);
        Self {
            font,
            scale,
            middle: nought.mesh_bounds.center().y,
            atlas: ui
                .fonts(|fonts| fonts.font_image_size())
                .map(|side| side as f32),
        }
    }

    pub fn font(&self) -> FontId {
        self.font.clone()
    }

    /// Width of `figure` as struck, in design points.
    pub fn width(&self, painter: &Painter, figure: String) -> f32 {
        painter
            .layout_no_wrap(figure, self.font.clone(), ink::STAMP)
            .size()
            .x
            / self.scale
    }

    /// Strike `figure` into the face with its middle `arc` below the crown,
    /// which stands at `crown` on the screen. Each character is laid on the
    /// face where its own middle falls, and foreshortened as the face is
    /// there: a figure at the crown is struck square, pixel for pixel. It
    /// keeps its ink however little light reaches it; the lit lip of its
    /// stamping fails with the light.
    pub fn strike(&self, painter: &Painter, crown: Pos2, arc: f32, figure: &str) {
        let galley = painter.layout_no_wrap(figure.to_owned(), self.font.clone(), ink::STAMP);
        let grid = painter.pixels_per_point();
        let snap = |place: f32| (place * grid).round() / grid;
        let left = snap(crown.x - galley.size().x * 0.5);
        let top = snap(crown.y - self.middle);
        let [mut lip, mut stamp] = [Mesh::default(), Mesh::default()];
        for row in &galley.rows {
            let glyphs = &row.row.visuals.mesh;
            let base = stamp.vertices.len() as u32;
            for glyph in glyphs.vertices.as_chunks::<4>().0 {
                let level = |vertex: &epaint::Vertex| row.pos.y + vertex.pos.y - self.middle;
                let middle = glyph.iter().map(level).sum::<f32>() / 4.0;
                let angle = (arc + middle / self.scale) / RADIUS;
                let (sine, cosine) = angle.sin_cos();
                let seen = angle.abs() < FRAC_PI_2;
                let light = (1.0 + (RADIUS * cosine - AXLE) / FATHOM).clamp(0.0, 1.0);
                for vertex in glyph {
                    let at = pos2(
                        left + row.pos.x + vertex.pos.x,
                        top + self.middle
                            + RADIUS * self.scale * sine
                            + (level(vertex) - middle) * cosine,
                    );
                    let uv = pos2(vertex.uv.x / self.atlas[0], vertex.uv.y / self.atlas[1]);
                    let shown = |ink: Color32, strength: f32| {
                        ink.gamma_multiply(if seen { strength } else { 0.0 })
                    };
                    lip.vertices.push(epaint::Vertex {
                        pos: at + vec2(0.0, cosine),
                        uv,
                        color: shown(ink::STAMP_LIP, light),
                    });
                    stamp.vertices.push(epaint::Vertex {
                        pos: at,
                        uv,
                        color: shown(ink::STAMP, 1.0),
                    });
                }
            }
            for mesh in [&mut lip, &mut stamp] {
                mesh.indices
                    .extend(glyphs.indices.iter().map(|index| base + index));
            }
        }
        painter.extend([Shape::mesh(lip), Shape::mesh(stamp)]);
    }
}
