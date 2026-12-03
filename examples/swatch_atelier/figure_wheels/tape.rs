//! The figure a wheel cannot show. A figure typed between two lines is kept
//! as it was typed, and the wheel goes to the line nearest it. Whoever typed
//! it tears a length off a roll of masking tape, pens the figure on it, and
//! sticks it to the crystal over the crown, none too straight. It comes off
//! when the wheel is next turned.

use brass_poolrooms::egui::{Color32, FontId, Painter, Pos2, Shape, Stroke, Vec2, epaint, vec2};

/// The tape, its shadow on the crystal, and the pen.
const TAPE: Color32 = Color32::from_rgba_unmultiplied_const(226, 204, 150, 238);
const SHADOW: Color32 = Color32::from_black_alpha(90);
const PEN: Color32 = Color32::from_rgb(20, 22, 50);
/// Half the width of the roll, and the tape left either side of the figure.
const ROLL: f32 = 4.9;
const SPARE: f32 = 3.0;
/// The least and the most it is stuck out of true, in radians.
const ASKEW: [f32; 2] = [0.035, 0.1];
/// How far out of square an end is torn, how far a character strays from
/// the line it is penned on, and how far it leans from the rest.
const TORN: f32 = 1.1;
const STRAY: f32 = 0.45;
const LEAN: f32 = 0.07;

/// A hand's unevenness: the same for the same figure, each draw between −1
/// and 1.
struct Hand(u64);

impl Hand {
    fn draw(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) >> 40) as f32 / (1_u64 << 23) as f32 - 1.0
    }
}

/// Stick a length of tape over `crown` with `penned`, which is how `figure`
/// is written, on it.
pub fn stick(painter: &Painter, crown: Pos2, scale: f32, font: FontId, penned: &str, figure: f64) {
    let mut hand = Hand(figure.to_bits());
    let askew = hand.draw();
    let askew = askew.signum() * (ASKEW[0] + (ASKEW[1] - ASKEW[0]) * askew.abs());
    let turned = |by: Vec2, angle: f32| {
        let (sine, cosine) = angle.sin_cos();
        vec2(by.x * cosine - by.y * sine, by.x * sine + by.y * cosine)
    };
    let letters = penned
        .chars()
        .map(|letter| painter.layout_no_wrap(letter.to_string(), font.clone(), PEN))
        .collect::<Vec<_>>();
    let long = letters.iter().map(|letter| letter.size().x).sum::<f32>();
    let [half, roll] = [0.5 * long + SPARE * scale, ROLL * scale];
    let ends = [-1.0, 1.0].map(|side| {
        let torn = hand.draw() * TORN * scale;
        [side * half + torn, side * half - torn]
    });
    let length = [
        vec2(ends[0][0], -roll),
        vec2(ends[1][0], -roll),
        vec2(ends[1][1], roll),
        vec2(ends[0][1], roll),
    ]
    .map(|corner| crown + turned(corner, askew));
    let cast = vec2(0.4, 0.9) * scale;
    let _ = painter.add(Shape::convex_polygon(
        length.map(|corner| corner + cast).into(),
        SHADOW,
        Stroke::NONE,
    ));
    let _ = painter.add(Shape::convex_polygon(length.into(), TAPE, Stroke::NONE));
    let mut along = -0.5 * long;
    for letter in letters {
        let size = letter.size();
        let middle = vec2(along + 0.5 * size.x, hand.draw() * STRAY * scale);
        let lean = askew + hand.draw() * LEAN;
        along += size.x;
        let corner = crown + turned(middle, askew) - turned(0.5 * size, lean);
        let _ = painter.add(epaint::TextShape::new(corner, letter, PEN).with_angle(lean));
    }
}
