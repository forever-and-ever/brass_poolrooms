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
