//! The stamped strip and its two rivets.

use super::{Model, plate, sphere_dome};

/// Padding from a legend to the rectangular edges of its plaque.
pub const ROOM: [f32; 2] = [9.8, 3.6];
/// Separation from an adjoining plaque.
pub const GAP: f32 = 3.0;
/// The distance along an edge from which its point is drawn.
pub const SPUR: f32 = 5.5;
const FACE: f32 = 1.5;
const RIVET: f32 = 3.2;
const BEVEL: f32 = 0.8;

/// One face of the strip, chamfered about its outline.
pub fn die(outline: &[[f32; 2]]) -> Model {
    plate(outline, [0.0; 2], [0.0, FACE], BEVEL)
}

/// A rivet standing in the face at one end of its strip.
pub fn rivet(half: f32, end: f32) -> Model {
    sphere_dome(end * (half - RIVET), 0.0, FACE, 1.1, 1.1, 0.7, 4, 8, true)
}

/// Draw a corner or edge midpoint of a strip in plan toward `tip`.
pub fn pointed([wide, tall]: [f32; 2], [x, y]: [f32; 2], tip: [f32; 2]) -> Vec<[f32; 2]> {
    let corners = [[-wide, -tall], [wide, -tall], [wide, tall], [-wide, tall]];
    let at = super::Vec3::new(x, y, 0.0);
    let spur = |[x, y]: [f32; 2]| {
        let toward = super::Vec3::new(x, y, 0.0);
        let step = at + (toward - at).normalized() * SPUR;
        [step.x, step.y]
    };
    let mut outline = Vec::with_capacity(7);
    let same = |[a, b]: [f32; 2]| (a - x).hypot(b - y) < 1e-3;
    for (index, corner) in corners.into_iter().enumerate() {
        let [back, next] = [corners[(index + 3) % 4], corners[(index + 1) % 4]];
        if same(corner) {
            outline.extend([spur(back), tip, spur(next)]);
        } else {
            outline.push(corner);
            if same([
                f32::midpoint(corner[0], next[0]),
                f32::midpoint(corner[1], next[1]),
            ]) {
                outline.extend([spur(corner), tip, spur(next)]);
            }
        }
    }
    outline
}
