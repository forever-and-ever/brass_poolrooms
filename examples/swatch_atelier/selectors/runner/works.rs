//! The runner bench: a pushbroom view through the shared foundry, and the
//! stock every runner is assembled from. Dies are authored in the rail frame:
//! x along the rail, y across it, z toward the viewer, with the engraved bed
//! in the assembly plane.

use std::f32::consts::{FRAC_PI_2, TAU};

use brass_foundry::{EYE_Z, LIGHT_Y, LIGHT_Z, Model, Vec3, Vertex};
use brass_poolrooms::egui::{Pos2, Rect, Shape, Vec2, vec2};

use crate::swatch_atelier::forge::{Forged, Forging, Laid, Material, cylinder_segment, forged};

/// A rail is translation-invariant, so its camera is a line rather than a
/// point: the eye rides above every station and perspective survives only
/// across the rail. The bench warps each die so that the foundry's point
/// camera composes exactly that view. Contacts along the rail stay true, and
/// one runner pose is valid at every station.
pub struct Bench {
    datum: Pos2,
    scale: f32,
    ladder: bool,
    laid: Laid,
}

impl Bench {
    /// A bench whose rail origin sits at screen position `datum`. A ladder
    /// runs its rail down-screen.
    pub fn new(datum: Pos2, scale: f32, ladder: bool) -> Self {
        Self {
            datum,
            scale,
            ladder,
            laid: Laid::default(),
        }
    }

    /// An empty bench sharing this one's view.
    pub fn fresh(&self) -> Self {
        Self::new(self.datum, self.scale, self.ladder)
    }

    /// Screen displacement of a rail-frame displacement.
    pub fn swing(&self, along: f32, across: f32) -> Vec2 {
        let turned = if self.ladder {
            vec2(-across, along)
        } else {
            vec2(along, across)
        };
        turned * self.scale
    }

    /// Screen position of a rail-frame point.
    pub fn spot(&self, point: Vec3) -> Pos2 {
        self.datum + self.swing(point.x, point.y * EYE_Z / (EYE_Z - point.z))
    }

    /// Screen rectangle spanned by two rail-frame points.
    pub fn rect(&self, a: Vec3, b: Vec3) -> Rect {
        Rect::from_two_pos(self.spot(a), self.spot(b))
    }

    /// Rail coordinate beneath a screen position.
    pub fn along(&self, pos: Pos2) -> f32 {
        let offset = pos - self.datum;
        (if self.ladder { offset.y } else { offset.x }) / self.scale
    }

    fn turned(&self, model: &Model, warp: impl Fn(Vec3) -> Vec3) -> Model {
        if self.ladder {
            model.transformed(
                |point| warp(point.rotate_z(FRAC_PI_2)),
                |normal| normal.rotate_z(FRAC_PI_2),
            )
        } else {
            model.transformed(warp, |normal| normal)
        }
    }

    fn stamp(&mut self, station: f32, forged: &Forged) {
        let origin = self.datum + self.swing(station, 0.0);
        forged.lay(&mut self.laid, origin, self.scale);
    }

    /// Forge a die standing at `station` along the rail.
    pub fn forge(&mut self, station: f32, model: &Model, material: Material) {
        let ladder = self.ladder;
        let posed = self.turned(model, |point| {
            let squeeze = (EYE_Z - point.z) / EYE_Z;
            if ladder {
                Vec3::new(point.x, point.y * squeeze, point.z)
            } else {
                Vec3::new(point.x * squeeze, point.y, point.z)
            }
        });
        self.stamp(station, &forged(&posed, Forging::Lit(material)));
    }

    /// Cast the die's key-light shadow onto the plane `receiver`.
    pub fn shadow(&mut self, station: f32, model: &Model, receiver: f32, alpha: u8) {
        let ladder = self.ladder;
        let squeeze = (EYE_Z - receiver) / EYE_Z;
        let rake = -LIGHT_Y / LIGHT_Z;
        let posed = self.turned(model, |point| {
            if ladder {
                let reach = rake * (point.z - receiver);
                Vec3::new(point.x, (point.y + reach) * squeeze - reach, point.z)
            } else {
                Vec3::new(point.x * squeeze, point.y, point.z)
            }
        });
        self.stamp(
            station,
            &forged(&posed, Forging::Shadow { receiver, alpha }),
        );
    }

    /// Forge a bar too long for one station as two capped ends and an open
    /// span, so each end bevel is judged from above its own station.
    pub fn forge_span(&mut self, bar: &Bar, material: Material) {
        for (station, piece) in bar.pieces() {
            self.forge(station, &piece, material);
        }
    }

    /// Cast a long bar's shadow onto the plane `receiver`.
    pub fn shadow_span(&mut self, bar: &Bar, receiver: f32, alpha: u8) {
        for (station, piece) in bar.pieces() {
            self.shadow(station, &piece, receiver, alpha);
        }
    }

    /// Surrender everything forged so far as one shape.
    pub fn shape(&mut self, pixels_per_point: f32) -> Shape {
        std::mem::take(&mut self.laid).shape(pixels_per_point)
    }
}

/// A prismatic bar lying along the rail.
#[derive(Clone, Copy)]
pub struct Bar {
    pub along: [f32; 2],
    pub across: [f32; 2],
    pub rise: [f32; 2],
    pub bevel: f32,
}

impl Bar {
    fn pieces(&self) -> [(f32, Model); 3] {
        let [low, high] = self.along;
        let cap = (self.bevel * 2.0).max(1.0).min((high - low) * 0.25);
        let piece = |half, ends| {
            slab(
                half,
                self.across,
                self.rise,
                Sides {
                    flank: [self.bevel; 2],
                    ends,
                },
            )
        };
        [
            (low + cap * 0.5, piece(cap * 0.5, [Some(self.bevel), None])),
            (
                f32::midpoint(low, high),
                piece((high - low) * 0.5 - cap, [None, None]),
            ),
            (high - cap * 0.5, piece(cap * 0.5, [None, Some(self.bevel)])),
        ]
    }
}

/// Bevels of a slab: both flanks always carry a face; an end is either open,
/// to butt against its continuation, or closed by a bevelled face.
#[derive(Clone, Copy)]
pub struct Sides {
    pub flank: [f32; 2],
    pub ends: [Option<f32>; 2],
}

impl Sides {
    /// The same bevel on every face.
    pub const fn all(bevel: f32) -> Self {
        Self {
            flank: [bevel; 2],
            ends: [Some(bevel); 2],
        }
    }
}

const UP: Vec3 = Vec3::new(0.0, 0.0, 1.0);

fn vertex(x: f32, y: f32, z: f32, normal: Vec3) -> Vertex {
    Vertex::new(Vec3::new(x, y, z), normal.normalized())
}

/// A frustum bar centred on its station: footprint `2 * half` along the rail
/// by `across`, rising through `rise` to a top inset by each face's bevel.
pub fn slab(half: f32, across: [f32; 2], rise: [f32; 2], sides: Sides) -> Model {
    let [w0, w1] = across;
    let [z0, z1] = rise;
    let climb = z1 - z0;
    let [fore, aft] = sides.flank;
    let [low, high] = sides.ends;
    let foot = [[-half, w0], [half, w0], [half, w1], [-half, w1]];
    let top = [
        [-half + low.unwrap_or(0.0), w0 + fore],
        [half - high.unwrap_or(0.0), w0 + fore],
        [half - high.unwrap_or(0.0), w1 - aft],
        [-half + low.unwrap_or(0.0), w1 - aft],
    ];
    let faces = [
        Some(Vec3::new(0.0, -climb, fore)),
        high.map(|bevel| Vec3::new(climb, 0.0, bevel)),
        Some(Vec3::new(0.0, climb, aft)),
        low.map(|bevel| Vec3::new(-climb, 0.0, bevel)),
    ];
    let mut model = Model::default();
    model.quad(top.map(|[x, y]| vertex(x, y, z1, UP)));
    for (side, normal) in faces.into_iter().enumerate() {
        let Some(normal) = normal else { continue };
        let next = (side + 1) % 4;
        model.quad([
            vertex(foot[side][0], foot[side][1], z0, normal),
            vertex(foot[next][0], foot[next][1], z0, normal),
            vertex(top[next][0], top[next][1], z1, normal),
            vertex(top[side][0], top[side][1], z1, normal),
        ]);
    }
    model
}

fn corners([along, across]: [f32; 2]) -> [[f32; 2]; 4] {
    [
        [-along, -across],
        [along, -across],
        [along, across],
        [-along, across],
    ]
}

/// Outward direction of each side of a rectangle, in `corners` order.
const OUTWARD: [[f32; 2]; 4] = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];

/// Four mitred faces joining a lower rectangle to an upper one. `lean` is the
/// outward and upward weight of every face normal.
fn ring(model: &mut Model, lower: ([f32; 2], f32), upper: ([f32; 2], f32), lean: [f32; 2]) {
    let (low, z_low) = (corners(lower.0), lower.1);
    let (high, z_high) = (corners(upper.0), upper.1);
    for (side, [x, y]) in OUTWARD.into_iter().enumerate() {
        let next = (side + 1) % 4;
        let facing = Vec3::new(x * lean[0], y * lean[0], lean[1]);
        model.quad([
            vertex(low[side][0], low[side][1], z_low, facing),
            vertex(low[next][0], low[next][1], z_low, facing),
            vertex(high[next][0], high[next][1], z_high, facing),
            vertex(high[side][0], high[side][1], z_high, facing),
        ]);
    }
}

/// A mitred four-bar frame around a window, chamfered outside and inside.
pub fn frame(outer: [f32; 2], inner: [f32; 2], rise: [f32; 2], chamfer: f32) -> Model {
    let [z0, z1] = rise;
    let climb = z1 - z0;
    let crown_outer = [outer[0] - chamfer, outer[1] - chamfer];
    let crown_inner = [inner[0] + chamfer, inner[1] + chamfer];
    let mut model = Model::default();
    ring(&mut model, (outer, z0), (crown_outer, z1), [climb, chamfer]);
    ring(&mut model, (crown_outer, z1), (crown_inner, z1), [0.0, 1.0]);
    ring(
        &mut model,
        (inner, z0),
        (crown_inner, z1),
        [-climb, chamfer],
    );
    model
}

/// One flat rim face of a cut crystal, as the optics need it.
#[derive(Clone, Copy)]
pub struct Facet {
    pub centre: Vec3,
    pub normal: Vec3,
    /// Opposite corners of the face. Flank facets own the mitred corners.
    pub span: [Vec3; 2],
}

/// A cut crystal: a flat table at height `table` over footprint `half`, then
/// rim facets of `(width, slope)` stepping outward and down to the girdle.
pub fn crystal(half: [f32; 2], table: f32, rim: &[(f32, f32)]) -> (Model, Vec<Facet>) {
    let band = rim.iter().map(|(width, _)| width).sum::<f32>();
    let mut inner = [half[0] - band, half[1] - band];
    let mut z_inner = table;
    let mut model = Model::default();
    model.quad(corners(inner).map(|[x, y]| vertex(x, y, table, UP)));
    let mut facets = Vec::with_capacity(rim.len() * 4);
    for &(width, slope) in rim {
        let outer = [inner[0] + width, inner[1] + width];
        let z_outer = z_inner - width * slope.tan();
        let (sine, cosine) = slope.sin_cos();
        ring(
            &mut model,
            (outer, z_outer),
            (inner, z_inner),
            [sine, cosine],
        );
        for [x, y] in OUTWARD {
            let (centre, span) = if y == 0.0 {
                (
                    x * f32::midpoint(inner[0], outer[0]),
                    [
                        Vec3::new(x * inner[0], -inner[1], z_inner),
                        Vec3::new(x * outer[0], inner[1], z_inner),
                    ],
                )
            } else {
                (
                    y * f32::midpoint(inner[1], outer[1]),
                    [
                        Vec3::new(-outer[0], y * inner[1], z_inner),
                        Vec3::new(outer[0], y * outer[1], z_outer),
                    ],
                )
            };
            facets.push(Facet {
                centre: Vec3::new(
                    x.abs() * centre,
                    y.abs() * centre,
                    f32::midpoint(z_inner, z_outer),
                ),
                normal: Vec3::new(x * sine, y * sine, cosine),
                span,
            });
        }
        inner = outer;
        z_inner = z_outer;
    }
    (model, facets)
}

/// A right prism over a convex outline.
pub fn prism(outline: &[[f32; 2]], rise: [f32; 2]) -> Model {
    let [z0, z1] = rise;
    let count = outline.len() as f32;
    let centre = outline.iter().fold([0.0, 0.0], |sum, point| {
        [sum[0] + point[0] / count, sum[1] + point[1] / count]
    });
    let top = |[x, y]: [f32; 2]| vertex(x, y, z1, UP);
    let mut model = Model::default();
    for index in 1..outline.len().saturating_sub(1) {
        model.triangle(
            top(outline[0]),
            top(outline[index]),
            top(outline[index + 1]),
        );
    }
    for (index, &[x0, y0]) in outline.iter().enumerate() {
        let [x1, y1] = outline[(index + 1) % outline.len()];
        let wall = [y1 - y0, x0 - x1];
        let outward = wall[0] * (f32::midpoint(x0, x1) - centre[0])
            + wall[1] * (f32::midpoint(y0, y1) - centre[1]);
        let normal = Vec3::new(wall[0], wall[1], 0.0) * outward.signum();
        model.quad([
            vertex(x0, y0, z0, normal),
            vertex(x1, y1, z0, normal),
            vertex(x1, y1, z1, normal),
            vertex(x0, y0, z1, normal),
        ]);
    }
    model
}

/// A solid of one section all the way across the rail. `section` is its
/// outline in the plane of travel, as places along the rail and heights above
/// the bed, star-shaped about its own centre; `across` is the two faces it is
/// cut off at, ascending.
pub fn extrusion(section: &[[f32; 2]], across: [f32; 2]) -> Model {
    let count = section.len() as f32;
    let centre = section.iter().fold([0.0, 0.0], |sum, point| {
        [sum[0] + point[0] / count, sum[1] + point[1] / count]
    });
    let mut model = Model::default();
    for (index, &[x0, z0]) in section.iter().enumerate() {
        let [x1, z1] = section[(index + 1) % section.len()];
        let wall = [z1 - z0, x0 - x1];
        let outward = wall[0] * (f32::midpoint(x0, x1) - centre[0])
            + wall[1] * (f32::midpoint(z0, z1) - centre[1]);
        let normal = Vec3::new(wall[0], 0.0, wall[1]) * outward.signum();
        model.quad([
            vertex(x0, across[0], z0, normal),
            vertex(x1, across[0], z1, normal),
            vertex(x1, across[1], z1, normal),
            vertex(x0, across[1], z0, normal),
        ]);
        for (face, outward) in [(across[0], -1.0), (across[1], 1.0)] {
            let normal = Vec3::new(0.0, outward, 0.0);
            model.triangle(
                vertex(centre[0], face, centre[1], normal),
                vertex(x0, face, z0, normal),
                vertex(x1, face, z1, normal),
            );
        }
    }
    model
}

/// A spur pinion standing on its rim, its axle across the rail at `height`.
/// At no `turn` a tooth stands straight up; a positive turn carries it down
/// the rail.
pub fn pinion(
    teeth: usize,
    pitch_radius: f32,
    tooth: f32,
    face: f32,
    height: f32,
    turn: f32,
) -> Model {
    let pitch = TAU / teeth as f32;
    let [root, tip] = [pitch_radius - tooth * 0.5, pitch_radius + tooth * 0.5];
    let rim = |radius: f32, angle: f32| [radius * angle.sin(), height + radius * angle.cos()];
    let section = (0..teeth)
        .flat_map(|index| {
            let angle = turn + pitch * index as f32;
            [
                rim(root, angle - 0.32 * pitch),
                rim(tip, angle - 0.16 * pitch),
                rim(tip, angle + 0.16 * pitch),
                rim(root, angle + 0.32 * pitch),
            ]
        })
        .collect::<Vec<_>>();
    extrusion(&section, [-face * 0.5, face * 0.5])
}

/// A helical spring wound between two points of a level axis.
pub fn coil(from: Vec3, to: Vec3, radius: f32, turns: f32, wire: f32) -> Model {
    let axis = to - from;
    let mut model = Model::default();
    if axis.length() <= 1e-3 {
        return model;
    }
    let side = axis.cross(UP).normalized();
    let steps = (turns * 10.0).ceil().max(1.0);
    let at = |step: f32| {
        let (sine, cosine) = (TAU * turns * step / steps).sin_cos();
        from + axis * (step / steps) + side * (radius * cosine) + UP * (radius * sine)
    };
    for step in 0..steps as u32 {
        let step = step as f32;
        model.append(cylinder_segment(at(step), at(step + 1.0), wire, wire, 5));
    }
    model
}

/// The die moved within its station.
pub fn shifted(model: &Model, along: f32, across: f32) -> Model {
    model.transformed(
        |point| Vec3::new(point.x + along, point.y + across, point.z),
        |normal| normal,
    )
}

/// The die reflected to face down the rail.
pub fn mirrored(model: &Model) -> Model {
    model.transformed(
        |point| Vec3::new(-point.x, point.y, point.z),
        |normal| Vec3::new(-normal.x, normal.y, normal.z),
    )
}

/// The die rocked about the cross-rail axis at height `pivot`; a positive
/// angle lifts its high-station end.
pub fn pitched(model: &Model, angle: f32, pivot: f32) -> Model {
    let (sine, cosine) = angle.sin_cos();
    let turn = |v: Vec3| Vec3::new(v.x * cosine - v.z * sine, v.y, v.z * cosine + v.x * sine);
    model.transformed(|point| turn(point - UP * pivot) + UP * pivot, turn)
}
