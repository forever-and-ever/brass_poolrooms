//! The Lockout Grille for any mechanism: a fine welded-wire mesh pillowed over
//! the hand volume, generated from the outline its frame follows and the
//! relief it must clear. It is the plunger's grille, as
//! `build/foundry_atlas.rs` forges it, carried to other footprints: the same
//! wire, weld and frame stock at the same pitch, woven the same way.

use std::f32::consts::TAU;

use brass_foundry::{Model, Vec3, Vertex};

use super::forge::sphere_dome;

/// The plunger grille's stock: the radii of its wire, its weld beads and its
/// frame, how far each of the two wire layers lies off the pillow they are
/// woven on, the pitch between wires, the nearest a wire stands to the edge,
/// and the height of the pillow's hem above whatever the frame sits on.
const WIRE: f32 = 0.645;
const WELD: f32 = 0.72;
const FRAME: f32 = 0.72;
const LAYER: f32 = 0.66;
const PITCH: f32 = 7.0;
const MARGIN: f32 = 6.3;
const HEM: f32 = 0.72;
/// Air kept between the mesh and what it covers, the headroom of the pillow's
/// crown over the tallest thing under it, and the gentlest and the steepest
/// shoulder a pillow may have, as powers of its reach. The gentlest is the
/// plunger grille's own.
const AIR: f32 = 1.0;
const HEADROOM: f32 = 1.08;
const SHOULDER: [f32; 2] = [4.0, 24.0];

/// Darkness of the shadow a grille's mesh throws on what it covers.
pub const SHADE: u8 = 46;

const UP: Vec3 = Vec3::new(0.0, 0.0, 1.0);

/// The outline a grille's frame follows: a rectangle of half-size `half`
/// whose corners, as deep as its shorter half, are rounded to a superellipse
/// of `power`.
#[derive(Clone, Copy)]
pub struct Edge {
    half: [f32; 2],
    power: f32,
}

impl Edge {
    /// A circle.
    pub const fn round(radius: f32) -> Self {
        Self {
            half: [radius; 2],
            power: 2.0,
        }
    }

    /// A rectangle with the plunger grille's corners.
    pub const fn square(half: [f32; 2]) -> Self {
        Self { half, power: 6.0 }
    }

    fn corner(self) -> f32 {
        self.half[0].min(self.half[1])
    }

    /// How far out a plan point lies: nothing over the middle, one on the
    /// edge.
    fn reach(self, x: f32, y: f32) -> f32 {
        let corner = self.corner();
        let [out, abeam] = [(x, self.half[0]), (y, self.half[1])]
            .map(|(place, half)| (place.abs() - (half - corner)).max(0.0) / corner);
        (out.powf(self.power) + abeam.powf(self.power)).powf(1.0 / self.power)
    }

    /// Half the length of the chord that crosses the outline at `station`
    /// along `axis`.
    fn chord(self, axis: usize, station: f32) -> f32 {
        let corner = self.corner();
        let out = ((station.abs() - (self.half[axis] - corner)) / corner).clamp(0.0, 1.0);
        self.half[1 - axis] - corner + corner * (1.0 - out.powf(self.power)).powf(1.0 / self.power)
    }

    /// The outline as a closed course.
    fn course(self) -> Vec<[f32; 2]> {
        const SAMPLES: usize = 40;
        let corner = self.corner();
        let side = |turn: f32, half: f32| {
            turn.signum() * (half - corner + corner * turn.abs().powf(2.0 / self.power))
        };
        (0..SAMPLES)
            .map(|sample| {
                let (sine, cosine) = (TAU * sample as f32 / SAMPLES as f32).sin_cos();
                [side(cosine, self.half[0]), side(sine, self.half[1])]
            })
            .collect()
    }
}

/// Where the wires of one direction stand across a half-width.
fn stations(half: f32) -> Vec<f32> {
    let count = ((2.0 * (half - MARGIN)) / PITCH).floor().max(0.0) as usize + 1;
    (0..count)
        .map(|wire| (wire as f32 - (count as f32 - 1.0) * 0.5) * PITCH)
        .collect()
}

/// A Lockout Grille: the pillow its mesh is woven on, which falls from a
/// crown `rise` above its hem as the `shoulder` power of the reach.
pub struct Grille {
    edge: Edge,
    rise: f32,
    shoulder: f32,
}

impl Grille {
    /// The lowest grille over `edge` that clears `relief`: the height, at each
    /// plan point, of what stands on the surface the frame sits on. The crown
    /// keeps its headroom over the tallest of it, and the shoulder is only as
    /// steep as the parts nearest the edge require.
    pub fn over(edge: Edge, relief: impl Fn(f32, f32) -> f32) -> Self {
        const CELL: f32 = 1.0;
        let cells = |half: f32| {
            (0..=(2.0 * half / CELL) as usize).map(move |cell| cell as f32 * CELL - half)
        };
        let needs = cells(edge.half[1])
            .flat_map(|y| cells(edge.half[0]).map(move |x| (x, y)))
            .filter_map(|(x, y)| {
                let reach = edge.reach(x, y);
                let need = relief(x, y) + AIR + LAYER + WIRE - HEM;
                (reach < 1.0 && need > 0.0).then_some((reach, need))
            })
            .collect::<Vec<_>>();
        let rise = HEADROOM * needs.iter().map(|(_, need)| *need).fold(0.0, f32::max);
        let shoulder = needs
            .iter()
            .filter(|(reach, _)| *reach > 0.0)
            .map(|(reach, need)| (1.0 - need / rise).ln() / reach.ln())
            .fold(SHOULDER[0], f32::max)
            .min(SHOULDER[1]);
        Self {
            edge,
            rise,
            shoulder,
        }
    }

    /// The pillow above a plan point, and its normal there.
    fn pillow(&self, x: f32, y: f32) -> (Vec3, Vec3) {
        const NUDGE: f32 = 0.05;
        let height = |x: f32, y: f32| {
            HEM + self.rise * (1.0 - self.edge.reach(x, y).min(1.0).powf(self.shoulder))
        };
        let fall = |ahead: f32, behind: f32| (behind - ahead) / (2.0 * NUDGE);
        (
            Vec3::new(x, y, height(x, y)),
            Vec3::new(
                fall(height(x + NUDGE, y), height(x - NUDGE, y)),
                fall(height(x, y + NUDGE), height(x, y - NUDGE)),
                1.0,
            )
            .normalized(),
        )
    }

    /// A point of a wire lying `layer` off the pillow. The two layers close on
    /// each other at the hem.
    fn strand(&self, x: f32, y: f32, layer: f32) -> Vec3 {
        let (point, normal) = self.pillow(x, y);
        point + normal * (layer * (1.0 - self.edge.reach(x, y).min(1.0).powi(8)))
    }

    /// The grille as one die, its frame sitting on a surface at height
    /// `seat`: two layers of wire, a weld bead at every crossing, and the
    /// frame.
    pub fn die(&self, seat: f32) -> Model {
        /// Longest stretch of wire drawn straight.
        const SPAN: f32 = 2.0;
        let stations = self.edge.half.map(stations);
        let mut model = Model::default();
        for (axis, layer) in [(0, LAYER), (1, -LAYER)] {
            for &station in &stations[axis] {
                let chord = self.edge.chord(axis, station);
                let spans = ((2.0 * chord / SPAN).ceil() as usize).max(2);
                let course = (0..=spans)
                    .map(|span| {
                        let along = chord * (2.0 * span as f32 / spans as f32 - 1.0);
                        if axis == 0 {
                            self.strand(station, along, layer)
                        } else {
                            self.strand(along, station, layer)
                        }
                    })
                    .collect::<Vec<_>>();
                let abeam = if axis == 0 {
                    Vec3::new(1.0, 0.0, 0.0)
                } else {
                    Vec3::new(0.0, 1.0, 0.0)
                };
                model.append(wire(&course, abeam, WIRE, false));
            }
        }
        for &x in &stations[0] {
            for &y in &stations[1] {
                if self.edge.reach(x, y) < 1.0 {
                    let bead = self.pillow(x, y).0;
                    model.append(sphere_dome(
                        bead.x, bead.y, bead.z, WELD, WELD, WELD, 4, 8, true,
                    ));
                }
            }
        }
        let hoop = self
            .edge
            .course()
            .into_iter()
            .map(|[x, y]| Vec3::new(x, y, HEM + FRAME))
            .collect::<Vec<_>>();
        model.append(wire(&hoop, UP, FRAME, true));
        model.transformed(|point| point + UP * seat, |normal| normal)
    }
}

/// A round wire through `course`, open at its ends or `closed` into a hoop.
/// `seed` sets which way the first ring of its skin faces, and is carried
/// along the wire without twist.
fn wire(course: &[Vec3], seed: Vec3, radius: f32, closed: bool) -> Model {
    const SIDES: usize = 8;
    let count = course.len();
    let neighbour = |index: usize, step: isize| {
        let wrapped = index as isize + step;
        if closed {
            course[wrapped.rem_euclid(count as isize) as usize]
        } else {
            course[wrapped.clamp(0, count as isize - 1) as usize]
        }
    };
    let mut axis = seed;
    let rings = (0..count)
        .map(|index| {
            let tangent = (neighbour(index, 1) - neighbour(index, -1)).normalized();
            let carried = axis - tangent * axis.dot(tangent);
            axis = if carried.length() > 0.01 {
                carried.normalized()
            } else {
                (seed - tangent * seed.dot(tangent)).normalized()
            };
            let wing = tangent.cross(axis).normalized();
            (0..SIDES)
                .map(|side| {
                    let (sine, cosine) = (TAU * side as f32 / SIDES as f32).sin_cos();
                    let normal = axis * cosine + wing * sine;
                    Vertex::new(course[index] + normal * radius, normal)
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut model = Model::default();
    for index in 0..if closed { count } else { count - 1 } {
        let next = (index + 1) % count;
        for side in 0..SIDES {
            let around = (side + 1) % SIDES;
            model.quad([
                rings[index][side],
                rings[next][side],
                rings[next][around],
                rings[index][around],
            ]);
        }
    }
    model
}
