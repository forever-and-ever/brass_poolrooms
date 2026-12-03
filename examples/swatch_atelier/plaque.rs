//! The plaque: a legend stamped in a plate of bare metal, which is riveted to
//! the panel beside what it names.

use brass_poolrooms::egui::{FontId, Painter, Pos2, Rect, Vec2, vec2};

use super::{
    forge::{ForgeBatch, paint_engraved_text, plate, sphere_dome},
    materials::{finish, ink},
};

/// The room a plaque leaves round its legend, and the gap it keeps from a
/// neighbour.
pub const ROOM: Vec2 = vec2(9.8, 3.6);
pub const GAP: f32 = 3.0;
/// Height of a plaque's face above the panel, how far in from each end its
/// rivets stand, how far along each edge its point is drawn from, and the
/// width of its chamfer.
const FACE: f32 = 1.5;
const RIVET: f32 = 3.2;
const SPUR: f32 = 5.5;
const BEVEL: f32 = 0.8;
/// The offset beneath which two points of a plaque are one.
const SQUARE: f32 = 1e-3;

/// One plaque, in design points.
pub struct Plaque {
    /// Centre of its rectangle.
    pub centre: Vec2,
    pub half: Vec2,
    /// Its outline about that centre.
    outline: Vec<[f32; 2]>,
}

impl Plaque {
    /// A level rectangle of half-size `half` about `centre`.
    pub fn level(centre: Vec2, half: Vec2) -> Self {
        Self {
            centre,
            half,
            outline: Self::corners(half)
                .map(|corner| [corner.x, corner.y])
                .to_vec(),
        }
    }

    /// The same, with one point of its rectangle drawn out to a point at
    /// `tip`. `from` is that point about the centre: a corner, or the middle
    /// of an edge.
    pub fn drawn(self, from: Vec2, tip: Vec2) -> Self {
        let tip = tip - self.centre;
        let corners = Self::corners(self.half);
        let spur = |corner: Vec2, toward: Vec2| corner + (toward - corner).normalized() * SPUR;
        let mut outline = Vec::with_capacity(7);
        for (index, corner) in corners.into_iter().enumerate() {
            let [last, next] = [corners[(index + 3) % 4], corners[(index + 1) % 4]];
            if (corner - from).length() < SQUARE {
                outline.extend([spur(corner, last), tip, spur(corner, next)]);
                continue;
            }
            outline.push(corner);
            if ((corner + next) * 0.5 - from).length() < SQUARE {
                outline.extend([spur(from, corner), tip, spur(from, next)]);
            }
        }
        Self {
            outline: outline
                .into_iter()
                .map(|point| [point.x, point.y])
                .collect(),
            ..self
        }
    }

    fn corners(half: Vec2) -> [Vec2; 4] {
        [
            vec2(-half.x, -half.y),
            vec2(half.x, -half.y),
            vec2(half.x, half.y),
            vec2(-half.x, half.y),
        ]
    }

    pub fn rect(&self) -> Rect {
        Rect::from_center_size(self.centre.to_pos2(), self.half * 2.0)
    }

    /// The rectangle grown to take in its point.
    pub fn reach(&self) -> Rect {
        let mut reach = self.rect();
        for [x, y] in &self.outline {
            reach.extend_with((self.centre + vec2(*x, *y)).to_pos2());
        }
        reach
    }

    /// Rivet it to the panel, its place reckoned from `origin` at `scale`,
    /// with `legend` stamped in it.
    pub fn fit(&self, painter: &Painter, origin: Pos2, scale: f32, legend: &str, font: FontId) {
        let at = origin + self.centre * scale;
        let die = plate(&self.outline, [0.0; 2], [0.0, FACE], BEVEL);
        let mut batch = ForgeBatch::with_scale(at, scale);
        batch.shadow(&die, 0.0, 140);
        batch.forge(&die, finish::MACHINED);
        for end in [-1.0, 1.0] {
            batch.forge(
                &sphere_dome(
                    end * (self.half.x - RIVET),
                    0.0,
                    FACE,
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
        paint_engraved_text(painter, at, legend, font, ink::STAMP, ink::STAMP_LIP);
    }
}
