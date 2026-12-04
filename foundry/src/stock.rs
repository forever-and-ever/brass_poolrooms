//! Orthographic foundry stock: solids shared by the mechanisms and the atelier.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::{Model, Vec3, Vertex};

mod grille;
pub mod plaque;
pub use grille::{Edge, FOOT, Grille, SHADE, Wrought};

/// Beveled rectangular slab centered at `(cx, cy)` rising from `z0` to `z1`.
pub fn beveled_slab(cx: f32, cy: f32, hw: f32, hh: f32, z0: f32, z1: f32, bevel: f32) -> Model {
    let mut model = Model::default();
    let b = bevel.min(hw * 0.45).min(hh * 0.45).max(0.0);
    let ihw = hw - b;
    let ihh = hh - b;
    let top_n = Vec3::new(0.0, 0.0, 1.0);
    let p_top = [
        Vec3::new(cx - ihw, cy - ihh, z1),
        Vec3::new(cx + ihw, cy - ihh, z1),
        Vec3::new(cx + ihw, cy + ihh, z1),
        Vec3::new(cx - ihw, cy + ihh, z1),
    ];
    let p_bot = [
        Vec3::new(cx - hw, cy - hh, z0),
        Vec3::new(cx + hw, cy - hh, z0),
        Vec3::new(cx + hw, cy + hh, z0),
        Vec3::new(cx - hw, cy + hh, z0),
    ];
    model.quad(p_top.map(|p| Vertex::new(p, top_n)));

    let dz = (z1 - z0).max(0.001);
    let edge_dirs = [
        Vec3::new(0.0, -dz, b).normalized(),
        Vec3::new(dz, 0.0, b).normalized(),
        Vec3::new(0.0, dz, b).normalized(),
        Vec3::new(-dz, 0.0, b).normalized(),
    ];
    for i in 0..4 {
        let j = (i + 1) % 4;
        let n = edge_dirs[i];
        model.quad([
            Vertex::new(p_bot[i], n),
            Vertex::new(p_bot[j], n),
            Vertex::new(p_top[j], n),
            Vertex::new(p_top[i], n),
        ]);
    }
    model
}

/// Flat floor quad inside an aperture.
pub fn floor_quad(hw: f32, hh: f32, z: f32) -> Model {
    let mut model = Model::default();
    let n = Vec3::new(0.0, 0.0, 1.0);
    model.quad([
        Vertex::new(Vec3::new(-hw, -hh, z), n),
        Vertex::new(Vec3::new(hw, -hh, z), n),
        Vertex::new(Vec3::new(hw, hh, z), n),
        Vertex::new(Vec3::new(-hw, hh, z), n),
    ]);
    model
}

/// The dish a rivet draws a face at height 0 down into as it is set: a cone
/// falling from `rim` to the foot of the rivet's head, `floor` in radius and
/// `depth` down.
pub fn dish(cx: f32, cy: f32, [rim, floor]: [f32; 2], depth: f32) -> Model {
    const SPOKES: usize = 16;
    let wall = |radius: f32, height: f32, spoke: usize| {
        let (sine, cosine) = (2.0 * PI * spoke as f32 / SPOKES as f32).sin_cos();
        Vertex::new(
            Vec3::new(cx + radius * cosine, cy + radius * sine, height),
            Vec3::new(-cosine * depth, -sine * depth, rim - floor).normalized(),
        )
    };
    let mut model = Model::default();
    for spoke in 0..SPOKES {
        model.quad([
            wall(rim, 0.0, spoke),
            wall(floor, -depth, spoke),
            wall(floor, -depth, spoke + 1),
            wall(rim, 0.0, spoke + 1),
        ]);
    }
    model
}

/// Gauge of a liner's sheet, how far its lip stands proud of what it lines,
/// the gap whatever abuts it leaves, the inside radius of its bends, and the
/// width of its open seam.
pub const GAUGE: f32 = 0.6;
/// Elevation of the liner lip above the panel.
pub const PROUD: f32 = 0.5;
const ABUT: f32 = 0.8;
const BEND: f32 = 0.7;
const SEAM: f32 = 0.6;

/// The margin a mechanism's envelope keeps round its cased hole, for the
/// shadow its lip throws.
pub const VERGE: f32 = 1.5;

/// The stock a liner is bent from and the way it is fitted: the gauge of the
/// sheet, the gap whatever is let into it leaves, the inside radius of its
/// bends, and the width of its open seam.
#[derive(Clone, Copy)]
pub struct Sheet {
    pub gauge: f32,
    pub abut: f32,
    pub bend: f32,
    pub seam: f32,
}

impl Sheet {
    /// The one every mechanism is cased in.
    pub const STANDARD: Self = Self {
        gauge: GAUGE,
        abut: ABUT,
        bend: BEND,
        seam: SEAM,
    };

    /// A casing of this stock round a part of half-size `part`, its sheet
    /// standing `gap` off the sides of its hole.
    pub fn casing(self, part: [f32; 2], gap: f32) -> Liner {
        Liner {
            clear: part.map(|half| half + self.abut),
            gap,
            stock: self,
        }
    }
}

/// A liner: one strip of dark sheet bent round the inside of a hole. It is
/// brought round three bends and closed at the fourth corner, where its end
/// butts its beginning and the seam is left open. It is the casing of every
/// mechanism, and the lining of every opening a part moves through.
#[derive(Clone, Copy)]
pub struct Liner {
    /// Half-size of the opening left inside the sheet.
    clear: [f32; 2],
    /// How far the sheet stands from the sides of its hole.
    gap: f32,
    stock: Sheet,
}

impl Liner {
    /// A casing filling a hole of half-size `hole`. It stands off the sides
    /// of the hole, and the part let into it stands as far off it, so the
    /// three are seen to be separate: a gap, the lip of the sheet standing a
    /// little proud, and a gap.
    pub fn lining(hole: [f32; 2]) -> Self {
        Self {
            clear: hole.map(|half| half - GAUGE - ABUT),
            gap: ABUT,
            stock: Sheet::STANDARD,
        }
    }

    /// A casing round a part of half-size `part` let into it.
    pub fn berthing(part: [f32; 2]) -> Self {
        Sheet::STANDARD.casing(part, ABUT)
    }

    /// A casing round an opening of half-size `clear`, in which what it
    /// holds stands free.
    pub const fn around(clear: [f32; 2]) -> Self {
        Self {
            clear,
            gap: ABUT,
            stock: Sheet::STANDARD,
        }
    }

    /// A lining driven into a hole cut square to its outside, round an
    /// opening of half-size `clear` that a part moves through. Its flats
    /// bear on the sides of the hole, which shows only at its corners,
    /// behind the round bends of the sheet.
    pub const fn driven(clear: [f32; 2]) -> Self {
        Self {
            clear,
            gap: 0.0,
            stock: Sheet::STANDARD,
        }
    }

    /// Half-size of the part let into a casing.
    pub fn berth(self) -> [f32; 2] {
        self.clear.map(|half| half - self.stock.abut)
    }

    /// Half-size of the sheet's outer face.
    pub fn outside(self) -> [f32; 2] {
        self.clear.map(|half| half + self.stock.gauge)
    }

    /// Half-size of the hole cut to take it.
    pub fn hole(self) -> [f32; 2] {
        self.clear.map(|half| half + self.stock.gauge + self.gap)
    }

    /// Its two dies about the origin, for a surface at height 0: the floor
    /// of its hole, and the lip of its sheet.
    pub fn dies(self) -> [Model; 2] {
        let [wide, tall] = self.hole();
        [floor_quad(wide, tall, 0.0), self.lip()]
    }

    /// The sheet's upper edge.
    fn lip(self) -> Model {
        const ARC: usize = 4;
        let [wide, tall] = self.clear;
        let Sheet {
            gauge, bend, seam, ..
        } = self.stock;
        // The sheet's inner edge and the way out through it, from the seam at
        // the lower left. The first run comes up the left side from the full
        // depth of the corner; the last, along the bottom, stops a seam short
        // of it.
        let mut course = vec![([-wide, tall + gauge], [-1.0, 0.0])];
        for (centre, quarter) in [
            ([-wide + bend, -tall + bend], 2.0),
            ([wide - bend, -tall + bend], 3.0),
            ([wide - bend, tall - bend], 0.0),
        ] {
            for step in 0..=ARC {
                let (sine, cosine) = (FRAC_PI_2 * (quarter + step as f32 / ARC as f32)).sin_cos();
                course.push((
                    [centre[0] + bend * cosine, centre[1] + bend * sine],
                    [cosine, sine],
                ));
            }
        }
        course.push(([-wide + seam, tall], [0.0, 1.0]));
        let up = Vec3::new(0.0, 0.0, 1.0);
        let edge = |([x, y], [out, down]): ([f32; 2], [f32; 2]), reach: f32| {
            Vertex::new(Vec3::new(x + out * reach, y + down * reach, PROUD), up)
        };
        let mut model = Model::default();
        for pair in course.windows(2) {
            model.quad([
                edge(pair[0], 0.0),
                edge(pair[1], 0.0),
                edge(pair[1], gauge),
                edge(pair[0], gauge),
            ]);
        }
        model
    }
}

/// A plate over `outline`, which is star-shaped about `hub` and may run
/// either way round: chamfered along every edge from its foot up to a face
/// inset by `bevel`.
pub fn plate(outline: &[[f32; 2]], hub: [f32; 2], [foot, brow]: [f32; 2], bevel: f32) -> Model {
    let up = Vec3::new(0.0, 0.0, 1.0);
    let hub = Vec3::new(hub[0], hub[1], 0.0);
    let count = outline.len();
    let at = |index: usize| {
        let [x, y] = outline[index % count];
        Vec3::new(x, y, 0.0)
    };
    // Each edge's normal must point into the metal, whichever way the
    // outline runs.
    let area: f32 = (0..count)
        .map(|index| at(index).x * at(index + 1).y - at(index + 1).x * at(index).y)
        .sum();
    let inward = |index: usize| {
        let edge = (at(index + 1) - at(index)).normalized();
        Vec3::new(-edge.y, edge.x, 0.0) * area.signum()
    };
    let inset = |index: usize| {
        let [before, after] = [inward(index + count - 1), inward(index)];
        at(index) + (before + after) * (bevel / (1.0 + before.dot(after)))
    };
    let face = |point: Vec3| Vertex::new(Vec3::new(point.x, point.y, brow), up);
    let mut model = Model::default();
    for index in 0..count {
        let [low, high] = [[at(index), at(index + 1)], [inset(index), inset(index + 1)]];
        model.triangle(face(hub), face(high[0]), face(high[1]));
        let outward = inward(index) * -1.0;
        let climb = brow - foot;
        let lean = Vec3::new(outward.x * climb, outward.y * climb, bevel).normalized();
        model.quad([
            Vertex::new(Vec3::new(low[0].x, low[0].y, foot), lean),
            Vertex::new(Vec3::new(low[1].x, low[1].y, foot), lean),
            Vertex::new(Vec3::new(high[1].x, high[1].y, brow), lean),
            Vertex::new(Vec3::new(high[0].x, high[0].y, brow), lean),
        ]);
    }
    model
}

/// A straight round rod of `radius` through the points of `course`, which lie
/// on one line. Its ends are open, and it carries a ring of vertices at every
/// point, so light that changes along it changes ring by ring.
pub fn rod(course: &[Vec3], radius: f32, segs: usize) -> Model {
    let mut model = Model::default();
    let (Some(first), Some(last)) = (course.first(), course.last()) else {
        return model;
    };
    let along = (*last - *first).normalized();
    let helper = if along.z.abs() < 0.9 {
        Vec3::new(0.0, 0.0, 1.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let across = along.cross(helper).normalized();
    let athwart = along.cross(across);
    let spoke = |index: usize| {
        let (sine, cosine) = (TAU * index as f32 / segs as f32).sin_cos();
        across * cosine + athwart * sine
    };
    for pair in course.windows(2) {
        for index in 0..segs {
            let [near, far] = [spoke(index), spoke(index + 1)];
            model.quad([
                Vertex::new(pair[0] + near * radius, near),
                Vertex::new(pair[0] + far * radius, far),
                Vertex::new(pair[1] + far * radius, far),
                Vertex::new(pair[1] + near * radius, near),
            ]);
        }
    }
    model
}

/// Z-axis cylinder or frustum centered at `(cx, cy)` from `z0` to `z1`.
pub fn cylinder_z(
    cx: f32,
    cy: f32,
    z0: f32,
    z1: f32,
    r_bot: f32,
    r_top: f32,
    segs: usize,
) -> Model {
    let mut model = Model::default();
    let dz = (z1 - z0).max(0.001);
    let slope_z = (r_bot - r_top) / dz;
    let top_n = Vec3::new(0.0, 0.0, 1.0);
    let top_center = Vertex::new(Vec3::new(cx, cy, z1), top_n);

    for i in 0..segs {
        let a0 = TAU * (i as f32) / (segs as f32);
        let a1 = TAU * ((i + 1) as f32) / (segs as f32);
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();
        let n0 = Vec3::new(c0, s0, slope_z).normalized();
        let n1 = Vec3::new(c1, s1, slope_z).normalized();
        let b0 = Vec3::new(cx + c0 * r_bot, cy + s0 * r_bot, z0);
        let b1 = Vec3::new(cx + c1 * r_bot, cy + s1 * r_bot, z0);
        let t0 = Vec3::new(cx + c0 * r_top, cy + s0 * r_top, z1);
        let t1 = Vec3::new(cx + c1 * r_top, cy + s1 * r_top, z1);
        model.quad([
            Vertex::new(b0, n0),
            Vertex::new(b1, n1),
            Vertex::new(t1, n1),
            Vertex::new(t0, n0),
        ]);
        if r_top > 0.01 {
            model.triangle(top_center, Vertex::new(t0, top_n), Vertex::new(t1, top_n));
        }
    }
    model
}

/// Arbitrary oriented 3D cylinder / tapered shaft from `a` to `b`.
pub fn cylinder_segment(a: Vec3, b: Vec3, r_a: f32, r_b: f32, segs: usize) -> Model {
    let mut model = Model::default();
    let axis = b - a;
    let len = axis.length();
    if len <= 1e-4 {
        return model;
    }
    let w = axis / len;
    let helper = if w.z.abs() < 0.9 {
        Vec3::new(0.0, 0.0, 1.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let u = w.cross(helper).normalized();
    let v = w.cross(u).normalized();
    let slope = (r_a - r_b) / len;

    for i in 0..segs {
        let t0 = TAU * (i as f32) / (segs as f32);
        let t1 = TAU * ((i + 1) as f32) / (segs as f32);
        let (s0, c0) = t0.sin_cos();
        let (s1, c1) = t1.sin_cos();
        let d0 = u * c0 + v * s0;
        let d1 = u * c1 + v * s1;
        let n0 = (d0 + w * slope).normalized();
        let n1 = (d1 + w * slope).normalized();
        let p_a0 = a + d0 * r_a;
        let p_a1 = a + d1 * r_a;
        let p_b0 = b + d0 * r_b;
        let p_b1 = b + d1 * r_b;
        model.quad([
            Vertex::new(p_a0, n0),
            Vertex::new(p_a1, n1),
            Vertex::new(p_b1, n1),
            Vertex::new(p_b0, n0),
        ]);
    }
    if r_a > 0.01 {
        let neg_w = Vec3::new(-w.x, -w.y, -w.z);
        let cap_center = Vertex::new(a, neg_w);
        for i in 0..segs {
            let t0 = TAU * (i as f32) / (segs as f32);
            let t1 = TAU * ((i + 1) as f32) / (segs as f32);
            let (s0, c0) = t0.sin_cos();
            let (s1, c1) = t1.sin_cos();
            let p0 = a + (u * c0 + v * s0) * r_a;
            let p1 = a + (u * c1 + v * s1) * r_a;
            model.triangle(cap_center, Vertex::new(p1, neg_w), Vertex::new(p0, neg_w));
        }
    }
    if r_b > 0.01 {
        let cap_center = Vertex::new(b, w);
        for i in 0..segs {
            let t0 = TAU * (i as f32) / (segs as f32);
            let t1 = TAU * ((i + 1) as f32) / (segs as f32);
            let (s0, c0) = t0.sin_cos();
            let (s1, c1) = t1.sin_cos();
            let p0 = b + (u * c0 + v * s0) * r_b;
            let p1 = b + (u * c1 + v * s1) * r_b;
            model.triangle(cap_center, Vertex::new(p0, w), Vertex::new(p1, w));
        }
    }
    model
}

/// Ellipsoidal dome or full sphere centered at `(cx, cy, cz)`.
pub fn sphere_dome(
    cx: f32,
    cy: f32,
    cz: f32,
    rx: f32,
    ry: f32,
    rz: f32,
    lat_steps: usize,
    lon_steps: usize,
    hemisphere_only: bool,
) -> Model {
    let mut model = Model::default();
    let max_phi = if hemisphere_only { FRAC_PI_2 } else { PI };
    for ilat in 0..lat_steps {
        let phi0 = max_phi * (ilat as f32) / (lat_steps as f32);
        let phi1 = max_phi * ((ilat + 1) as f32) / (lat_steps as f32);
        let (sp0, cp0) = phi0.sin_cos();
        let (sp1, cp1) = phi1.sin_cos();
        for ilon in 0..lon_steps {
            let th0 = TAU * (ilon as f32) / (lon_steps as f32);
            let th1 = TAU * ((ilon + 1) as f32) / (lon_steps as f32);
            let (st0, ct0) = th0.sin_cos();
            let (st1, ct1) = th1.sin_cos();

            let pt = |sp: f32, cp: f32, st: f32, ct: f32| {
                let nx = sp * ct;
                let ny = sp * st;
                let nz = cp;
                let pos = Vec3::new(cx + rx * nx, cy + ry * ny, cz + rz * nz);
                let norm =
                    Vec3::new(nx / rx.max(1e-3), ny / ry.max(1e-3), nz / rz.max(1e-3)).normalized();
                Vertex::new(pos, norm)
            };

            let v00 = pt(sp0, cp0, st0, ct0);
            let v01 = pt(sp0, cp0, st1, ct1);
            let v10 = pt(sp1, cp1, st0, ct0);
            let v11 = pt(sp1, cp1, st1, ct1);
            if ilat == 0 {
                model.triangle(v00, v10, v11);
            } else {
                model.quad([v00, v10, v11, v01]);
            }
        }
    }
    model
}
