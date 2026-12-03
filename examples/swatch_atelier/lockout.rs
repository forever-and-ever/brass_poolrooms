//! The Lockout Grille for any mechanism: a fine welded-wire mesh pillowed over
//! the hand volume, generated from the outline its wires come down on and the
//! relief it must clear. Its mesh is the plunger's, as
//! `build/foundry_atlas.rs` forges it, carried to other footprints: the same
//! wire stock at the same pitch, woven the same way, with a nugget of weld
//! wherever two wires cross. It is mounted one way everywhere. No frame runs
//! round it: every wire comes down outside the mechanism's casing, where its
//! end is beaten flat and screwed to the panel. A second mounting, riveted to
//! the casing's own sheet, is kept for comparison.

use std::f32::consts::TAU;

use brass_foundry::{Model, Vec3, Vertex};
use brass_poolrooms::egui;

use super::{
    forge::{ForgeBatch, GAUGE, Liner, PROUD, plate, sphere_dome},
    materials::{Material, finish},
};

/// The grille's stock: the radius of its wire, the radius and the half-height
/// of the nugget welded where two wires cross, how far each of the two wire
/// layers lies off the pillow they are woven on, the pitch between wires, the
/// nearest a wire stands to the edge, and the height of the pillow's hem
/// above the surface the wires come down on.
const WIRE: f32 = 0.645;
const LAYER: f32 = 0.66;
const WELD: [f32; 2] = [1.4, LAYER + WIRE + 0.55];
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

/// A wire's foot: how far outside a casing a wire comes down, how thick its
/// end is beaten, the radius of the spade that leaves, how far the spade
/// stands off where the wire lands, and the radius of the screw's head.
const STAND: f32 = 0.6;
const BEATEN: f32 = 0.5;
const SPADE: f32 = 1.2;
const NECK: f32 = 0.8;
const SCREW: f32 = 0.65;
/// How far a foot reaches beyond the outline its wire comes down on.
pub const FOOT: f32 = NECK + 2.0 * SPADE;
/// How far beyond its casing's hole a mechanism's envelope reaches, so that
/// the feet of a Lockout Grille stand inside it whether or not one is fitted.
pub const MOUNT: f32 = STAND + FOOT;

/// A wire's end on a casing: half the width it is beaten out to, and the
/// radius and the height of the head of the rivet through it.
const TAB: f32 = 1.0;
const RIVET: [f32; 2] = [0.7, 0.45];

/// Darkness of the shadow a grille's mesh throws on what it covers.
pub const SHADE: u8 = 46;

const UP: Vec3 = Vec3::new(0.0, 0.0, 1.0);

/// The outline a grille's wires come down on: a rectangle of half-size `half`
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

    /// The standard mounting over a casing whose hole has half-size `hole`:
    /// every wire comes down just outside it.
    pub fn about(hole: [f32; 2]) -> Self {
        Self::square(hole.map(|half| half + STAND))
    }

    /// The mounting on a casing whose sheet has an outer face of half-size
    /// `sheet`: every wire comes down on that face.
    pub const fn upon(sheet: [f32; 2]) -> Self {
        Self::square(sheet)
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
}

/// Where the wires of one direction stand across a half-width.
fn stations(half: f32) -> Vec<f32> {
    let count = ((2.0 * (half - MARGIN)) / PITCH).floor().max(0.0) as usize + 1;
    (0..count)
        .map(|wire| (wire as f32 - (count as f32 - 1.0) * 0.5) * PITCH)
        .collect()
}

/// Where the ends of a grille's wires are made fast.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mount {
    /// Outside the casing, each beaten into a spade and screwed down: the
    /// standard.
    Screwed,
    /// To the casing, each beaten flat, turned down the outside of its sheet
    /// and riveted through it.
    Riveted,
}

impl Mount {
    /// The mounting the Atelier has standing, which every grille over a
    /// casing takes: the standard, until the lever at the head of a page is
    /// thrown. It stands only while the two are being compared.
    pub fn standing(ctx: &egui::Context) -> Self {
        ctx.data(|data| data.get_temp(Self::order()))
            .unwrap_or(Self::Screwed)
    }

    /// Make this the standing mounting.
    pub fn stand(self, ctx: &egui::Context) {
        let _ = ctx.data_mut(|data| data.insert_temp(Self::order(), self));
    }

    fn order() -> egui::Id {
        egui::Id::new("lockout-mount")
    }

    /// The grille over `casing` that clears `relief`, mounted this way.
    pub fn grille(self, casing: Liner, relief: impl Fn(f32, f32) -> f32) -> Wrought {
        match self {
            Self::Screwed => Grille::over(Edge::about(casing.hole()), relief).wrought(0.0),
            Self::Riveted => Grille::over(Edge::upon(casing.outside()), relief).riveted(PROUD),
        }
    }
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
    /// plan point, of what stands on the surface the feet stand on. The crown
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

    /// The grille wrought for a surface at height `seat`: two layers of wire,
    /// a nugget of weld at every crossing, and a screwed foot at each end of
    /// every wire.
    pub fn wrought(&self, seat: f32) -> Wrought {
        self.woven(seat, foot, finish::DARK)
    }

    /// The grille wrought for a casing whose lip stands at height `lip`: its
    /// wires lie on the lip, and each end is riveted to the casing's sheet.
    /// The rivets are bare, like every fastener in a dark part.
    pub fn riveted(&self, lip: f32) -> Wrought {
        self.woven(lip + WIRE - HEM, hasp, finish::MACHINED)
    }

    /// The mesh over a surface at height `seat`, each end of every wire made
    /// fast by `fast` with a fastener of `stud`.
    fn woven(
        &self,
        seat: f32,
        fast: impl Fn([f32; 2], [f32; 2]) -> [Model; 2],
        stud: Material,
    ) -> Wrought {
        /// Longest stretch of wire drawn straight.
        const SPAN: f32 = 2.0;
        let stations = self.edge.half.map(stations);
        let [mut mesh, mut welds, mut fasteners] =
            [Model::default(), Model::default(), Model::default()];
        for (axis, layer) in [(0, LAYER), (1, -LAYER)] {
            for &station in &stations[axis] {
                let chord = self.edge.chord(axis, station);
                let plan = |along: f32| {
                    if axis == 0 {
                        [station, along]
                    } else {
                        [along, station]
                    }
                };
                let spans = ((2.0 * chord / SPAN).ceil() as usize).max(2);
                let course = (0..=spans)
                    .map(|span| {
                        let [x, y] = plan(chord * (2.0 * span as f32 / spans as f32 - 1.0));
                        self.strand(x, y, layer)
                    })
                    .collect::<Vec<_>>();
                let [abeam, along] = if axis == 0 {
                    [[1.0, 0.0], [0.0, 1.0]]
                } else {
                    [[0.0, 1.0], [1.0, 0.0]]
                };
                mesh.append(wire(&course, Vec3::new(abeam[0], abeam[1], 0.0), WIRE));
                for end in [-1.0, 1.0] {
                    let [flat, fastener] = fast(plan(end * chord), along.map(|part| part * end));
                    mesh.append(flat);
                    fasteners.append(fastener);
                }
            }
        }
        for &x in &stations[0] {
            for &y in &stations[1] {
                if self.edge.reach(x, y) < 1.0 {
                    let bead = self.pillow(x, y).0;
                    welds.append(sphere_dome(
                        bead.x, bead.y, bead.z, WELD[0], WELD[0], WELD[1], 5, 10, false,
                    ));
                }
            }
        }
        let seated = |model: Model| model.transformed(|point| point + UP * seat, |normal| normal);
        Wrought {
            mesh: seated(mesh),
            welds: seated(welds),
            fasteners: seated(fasteners),
            stud,
        }
    }
}

/// A grille wrought for its surface: the mesh with its wires' ends as one
/// die, the nuggets welded at its crossings as another, the fasteners
/// through its wires' ends as a third, and what the fasteners are made of.
/// A weld is left as it cooled, dark against the bare wire.
pub struct Wrought {
    pub mesh: Model,
    pub welds: Model,
    pub fasteners: Model,
    pub stud: Material,
}

impl Wrought {
    /// Throw the mesh's shadow on what it covers, at height `receiver`.
    pub fn shade(&self, batch: &mut ForgeBatch, receiver: f32) {
        batch.shadow(&self.mesh, receiver, SHADE);
    }

    /// Forge it over whatever the batch already holds.
    pub fn fit(&self, batch: &mut ForgeBatch) {
        batch.forge(&self.mesh, finish::MACHINED);
        batch.forge(&self.welds, finish::DARK);
        batch.forge(&self.fasteners, self.stud);
    }
}

/// The foot of a wire that comes down on the surface at `at`, running
/// `out`: its end beaten flat into a spade lying on the surface, and the
/// head of the screw through it.
fn foot(at: [f32; 2], out: [f32; 2]) -> [Model; 2] {
    const ARC: usize = 8;
    let place = |along: f32, abeam: f32| {
        [
            at[0] + out[0] * along - out[1] * abeam,
            at[1] + out[1] * along + out[0] * abeam,
        ]
    };
    let eye = NECK + SPADE;
    let mut outline = vec![place(0.0, -WIRE)];
    outline.extend((0..=ARC).map(|step| {
        let (sine, cosine) = (TAU / 3.0 * (2.0 * step as f32 / ARC as f32 - 1.0)).sin_cos();
        place(eye + SPADE * cosine, SPADE * sine)
    }));
    outline.push(place(0.0, WIRE));
    let [x, y] = place(eye, 0.0);
    [
        plate(&outline, [x, y], [0.0, BEATEN], 0.5 * BEATEN),
        sphere_dome(x, y, BEATEN, SCREW, SCREW, 0.5 * SCREW, 3, 8, true),
    ]
}

/// The end of a wire that comes down on the outer face of a casing's sheet
/// at `at`, running `out`: beaten flat and turned down that face, and the head
/// of the rivet through both, which shows on the sheet's inner face.
fn hasp(at: [f32; 2], out: [f32; 2]) -> [Model; 2] {
    let place = |along: f32, abeam: f32| {
        [
            at[0] + out[0] * along - out[1] * abeam,
            at[1] + out[1] * along + out[0] * abeam,
        ]
    };
    let tab = [
        place(0.0, -TAB),
        place(BEATEN, -TAB),
        place(BEATEN, TAB),
        place(0.0, TAB),
    ];
    let [x, y] = place(-GAUGE, 0.0);
    // The head's axis lies level and points into the casing.
    let turn = |point: Vec3| {
        Vec3::new(
            -out[1] * point.x - out[0] * point.z,
            out[0] * point.x - out[1] * point.z,
            point.y,
        )
    };
    let head = sphere_dome(0.0, 0.0, 0.0, RIVET[0], RIVET[0], RIVET[1], 3, 8, true)
        .transformed(|point| turn(point) + Vec3::new(x, y, -RIVET[0]), turn);
    [
        plate(&tab, place(0.5 * BEATEN, 0.0), [-1.0, WIRE], 0.15),
        head,
    ]
}

/// A round wire through `course`. `seed` sets which way the first ring of
/// its skin faces, and is carried along the wire without twist.
fn wire(course: &[Vec3], seed: Vec3, radius: f32) -> Model {
    const SIDES: usize = 8;
    let last = course.len() - 1;
    let mut axis = seed;
    let rings = (0..=last)
        .map(|index| {
            let tangent =
                (course[(index + 1).min(last)] - course[index.saturating_sub(1)]).normalized();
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
    for pair in rings.windows(2) {
        for side in 0..SIDES {
            let around = (side + 1) % SIDES;
            model.quad([
                pair[0][side],
                pair[1][side],
                pair[1][around],
                pair[0][around],
            ]);
        }
    }
    model
}
