//! Shared solid-geometry builders, the anvil that forges them, spring
//! kinematics, and architectural trim for the Poolrooms Swatch Atelier.
//!
//! Every 3D swatch here is real coherent x-y-z geometry under the single
//! Poolrooms 60° key light `L = (0, -1/2, sqrt(3)/2)`, seen by an eye at
//! infinity straight above the panel.

use std::{
    cell::RefCell,
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
    rc::Rc,
};

use brass_foundry::{LIGHT_Y, LIGHT_Z, Mesh, Model, Pixel, Vec3, Vertex, depth};
use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, Color32, FontId, Painter, Pos2, Rect, Shape, Vec2, pos2, vec2},
    water::{Poke, Surface},
};

use super::materials::{Material, finish};

/// What the anvil makes of a die.
#[derive(Clone, Copy, PartialEq)]
pub enum Forging {
    /// The die lit under a material law.
    Lit(Material),
    /// The die lit under a material law down an opening in the surface at
    /// height 0, where the light fails with depth: none reaches `fathom` down.
    Sunk { material: Material, fathom: f32 },
    /// The die's key-light shadow on the plane `receiver`.
    Shadow { receiver: f32, alpha: u8 },
}

/// One vertex of a forging: where it stands, the direction its feather
/// flares in (none for a vertex of the solid), and its colour.
#[derive(Clone, Copy)]
struct Struck {
    offset: Vec2,
    flare: Vec2,
    color: Color32,
}

/// One side of a facet, keyed by the pair of points it joins.
#[derive(Clone, Copy)]
struct Side {
    span: [u64; 2],
    facet: usize,
    from: u32,
    to: u32,
    apex: u32,
}

/// The sides of a forged mesh that need a feather, in painter order.
///
/// A raw triangle mesh is rasterized at one sample per pixel, so every side
/// across which the colour breaks is a staircase: a silhouette, or a crease
/// between facets shaded apart. Such a side belongs to the last-painted facet
/// meeting there. A side another facet shares, colours and all, lies within
/// one smooth surface and needs none.
fn feathered_sides(pixels: &[Pixel], indices: &[u32]) -> Vec<Side> {
    let point = |index: u32| {
        let [x, y] = pixels[index as usize].position;
        u64::from((x + 0.0).to_bits()) << 32 | u64::from((y + 0.0).to_bits())
    };
    let mut sides = Vec::with_capacity(indices.len());
    for (facet, corners) in indices.as_chunks::<3>().0.iter().enumerate() {
        for turn in 0..3 {
            let [from, to, apex] = [0, 1, 2].map(|step| corners[(turn + step) % 3]);
            let (a, b) = (point(from), point(to));
            if a != b {
                sides.push(Side {
                    span: [a.min(b), a.max(b)],
                    facet,
                    from,
                    to,
                    apex,
                });
            }
        }
    }
    sides.sort_unstable_by_key(|side| (side.span, side.facet));
    let mut feathered = sides
        .chunk_by(|a, b| a.span == b.span)
        .filter_map(|meeting| {
            let (last, earlier) = meeting.split_last()?;
            let continued = earlier.iter().any(|side| {
                [side.from, side.to] == [last.to, last.from]
                    || [side.from, side.to] == [last.from, last.to]
            });
            (!continued).then_some(*last)
        })
        .collect::<Vec<_>>();
    feathered.sort_unstable_by_key(|side| side.facet);
    feathered
}

/// The die as the atelier's eye sees it. That eye stands at infinity: every
/// sightline runs straight down -z, so no die implies a focal point and a part
/// looks the same wherever it stands. A face shows only if it leans toward the
/// eye. An upright wall is seen edge-on, which is not at all: volume is carried
/// by chamfers, crowned faces and cast shadows.
fn sighted(model: &Model, material: Material, light: impl Fn(f32) -> f32) -> Mesh {
    let mut facets = model
        .triangles
        .iter()
        .filter(|facet| facet.iter().map(|vertex| vertex.normal.z).sum::<f32>() > 0.0)
        .collect::<Vec<_>>();
    facets.sort_by(|a, b| depth(a).total_cmp(&depth(b)));
    let mut mesh = Mesh::default();
    for facet in facets {
        mesh.triangle(facet.map(|vertex| {
            let reach = light(vertex.position.z);
            let [lit, dark] = [material, finish::ABYSS].map(|law| law.shade(vertex));
            Pixel {
                position: [vertex.position.x, vertex.position.y],
                color: std::array::from_fn(|channel| {
                    let [lit, dark] = [lit, dark].map(|colour| f32::from(colour[channel]));
                    (dark + (lit - dark) * reach).round() as u8
                }),
            }
        }));
    }
    mesh
}

/// The key light's shadow of the die on the level plane `receiver`.
fn cast(model: &Model, receiver: f32, alpha: u8) -> Mesh {
    let rake = -LIGHT_Y / LIGHT_Z;
    let mut mesh = Mesh::default();
    for facet in &model.triangles {
        let normal = facet
            .iter()
            .fold(Vec3::ZERO, |sum, vertex| sum + vertex.normal);
        if normal.y * LIGHT_Y + normal.z * LIGHT_Z <= 0.0
            || facet.iter().any(|vertex| vertex.position.z <= receiver)
        {
            continue;
        }
        mesh.triangle(facet.map(|vertex| Pixel {
            position: [
                vertex.position.x,
                vertex.position.y + rake * (vertex.position.z - receiver),
            ],
            color: [0, 0, 0, alpha],
        }));
    }
    mesh
}

/// One forging: sighted, shaded, feathered, and ready to lay at any origin
/// and scale.
pub struct Forged {
    vertices: Vec<Struck>,
    indices: Vec<u32>,
}

impl Forged {
    fn new(model: &Model, forging: Forging) -> Self {
        let mesh = match forging {
            Forging::Lit(material) => sighted(model, material, |_| 1.0),
            Forging::Sunk { material, fathom } => sighted(model, material, |height| {
                (1.0 + height / fathom).clamp(0.0, 1.0)
            }),
            Forging::Shadow { receiver, alpha } => cast(model, receiver, alpha),
        };
        let mut vertices = mesh
            .vertices()
            .iter()
            .map(|pixel| {
                let [x, y] = pixel.position;
                let [r, g, b, a] = pixel.color;
                Struck {
                    offset: vec2(x, y),
                    flare: Vec2::ZERO,
                    color: Color32::from_rgba_unmultiplied(r, g, b, a),
                }
            })
            .collect::<Vec<_>>();
        let feathered = feathered_sides(mesh.vertices(), mesh.indices());
        let mut indices = Vec::with_capacity(mesh.indices().len() + feathered.len() * 6);
        let mut feathered = feathered.into_iter().peekable();
        for (facet, corners) in mesh.indices().as_chunks::<3>().0.iter().enumerate() {
            indices.extend_from_slice(corners);
            // A feather follows its facet, so nearer facets still cover it.
            while let Some(side) = feathered.next_if(|side| side.facet == facet) {
                let [from, to, apex] =
                    [side.from, side.to, side.apex].map(|index| vertices[index as usize]);
                let along = to.offset - from.offset;
                let across = vec2(along.y, -along.x).normalized();
                let flare = if across.dot(apex.offset - from.offset) > 0.0 {
                    -across
                } else {
                    across
                };
                let rim = vertices.len() as u32;
                vertices.extend([from, to].map(|foot| Struck {
                    flare,
                    color: Color32::TRANSPARENT,
                    ..foot
                }));
                indices.extend([side.from, side.to, rim + 1, side.from, rim + 1, rim]);
            }
        }
        Self { vertices, indices }
    }

    /// Lay this forging onto `laid` at `origin`, magnified by `scale`.
    pub fn lay(&self, laid: &mut Laid, origin: Pos2, scale: f32) {
        let base = laid.mesh.vertices.len() as u32;
        laid.mesh.vertices.reserve(self.vertices.len());
        laid.flares.reserve(self.vertices.len());
        for struck in &self.vertices {
            laid.mesh
                .colored_vertex(origin + struck.offset * scale, struck.color);
            laid.flares.push(struck.flare);
        }
        laid.mesh
            .indices
            .extend(self.indices.iter().map(|index| base + index));
    }
}

/// Forgings laid for one draw: a mesh and, for each of its vertices, the
/// direction its feather flares in.
#[derive(Default)]
pub struct Laid {
    mesh: egui::Mesh,
    flares: Vec<Vec2>,
}

impl Laid {
    /// Everything laid as one shape, each feather flared one physical pixel:
    /// the coverage ramp egui's tessellator gives its own shapes, and which a
    /// raw mesh must bring for itself.
    pub fn shape(mut self, pixels_per_point: f32) -> Shape {
        let feather = 1.0 / pixels_per_point;
        for (vertex, flare) in self.mesh.vertices.iter_mut().zip(&self.flares) {
            vertex.pos += *flare * feather;
        }
        Shape::mesh(self.mesh)
    }
}

/// A forging the anvil remembers, and the frame that last asked for it.
struct Recall {
    forging: Forging,
    asked: u64,
    forged: Rc<Forged>,
}

/// Every forging the present frame or the one before it asked for. The
/// benches are immediate-mode: without this memory each would reforge all of
/// its standing brass on every frame, though only a moving part's die changes.
#[derive(Default)]
struct Anvil {
    frame: u64,
    memory: HashMap<[u64; 2], Vec<Recall>>,
}

thread_local! {
    static ANVIL: RefCell<Anvil> = RefCell::default();
}

/// Forge `model`, or recall the identical forging.
pub fn forged(model: &Model, forging: Forging) -> Rc<Forged> {
    ANVIL.with_borrow_mut(|anvil| {
        let frame = anvil.frame;
        let recalls = anvil.memory.entry(brand(model)).or_default();
        if let Some(recall) = recalls.iter_mut().find(|recall| recall.forging == forging) {
            recall.asked = frame;
            return Rc::clone(&recall.forged);
        }
        let forged = Rc::new(Forged::new(model, forging));
        recalls.push(Recall {
            forging,
            asked: frame,
            forged: Rc::clone(&forged),
        });
        forged
    })
}

/// Open a frame: forget every forging the frame before did not ask for.
pub fn sweep_anvil() {
    ANVIL.with_borrow_mut(|anvil| {
        let frame = anvil.frame;
        anvil.memory.retain(|_, recalls| {
            recalls.retain(|recall| recall.asked == frame);
            !recalls.is_empty()
        });
        anvil.frame += 1;
    });
}

/// A die's identity: two independent multiply-xorshift lanes over every bit
/// of every vertex, wide enough that distinct dies never share a brand.
fn brand(model: &Model) -> [u64; 2] {
    let pair = |a: f32, b: f32| u64::from(a.to_bits()) << 32 | u64::from(b.to_bits());
    let stir = |lane: u64, by: u64| {
        let mixed = lane.wrapping_mul(by);
        mixed ^ (mixed >> 29)
    };
    let mut lanes = [
        0x243F_6A88_85A3_08D3 ^ model.triangles.len() as u64,
        0x1319_8A2E_0370_7344,
    ];
    for Vertex { position, normal } in model.triangles.iter().flatten() {
        for word in [
            pair(position.x, position.y),
            pair(position.z, normal.x),
            pair(normal.y, normal.z),
        ] {
            lanes[0] = stir(lanes[0] ^ word, 0x9E37_79B9_7F4A_7C15);
            lanes[1] = stir(lanes[1] ^ word, 0xC2B2_AE3D_27D4_EB4F);
        }
    }
    lanes
}

/// Accumulates 3D foundry shadows and lit meshes into one batched egui draw call.
pub struct ForgeBatch {
    origin: Pos2,
    scale: f32,
    laid: Laid,
}

impl ForgeBatch {
    pub fn new(origin: Pos2) -> Self {
        Self::with_scale(origin, 1.0)
    }

    pub fn with_scale(origin: Pos2, scale: f32) -> Self {
        Self {
            origin,
            scale,
            laid: Laid::default(),
        }
    }

    pub fn shadow(&mut self, model: &Model, receiver_z: f32, alpha: u8) {
        let shadow = Forging::Shadow {
            receiver: receiver_z,
            alpha,
        };
        forged(model, shadow).lay(&mut self.laid, self.origin, self.scale);
    }

    pub fn forge(&mut self, model: &Model, material: Material) {
        forged(model, Forging::Lit(material)).lay(&mut self.laid, self.origin, self.scale);
    }

    /// Forge a die that stands down an opening in the surface at height 0.
    /// It loses the light with depth, and none reaches `fathom` down.
    pub fn sink(&mut self, model: &Model, material: Material, fathom: f32) {
        forged(model, Forging::Sunk { material, fathom }).lay(
            &mut self.laid,
            self.origin,
            self.scale,
        );
    }

    pub fn paint(self, painter: &Painter) {
        if !self.laid.mesh.indices.is_empty() {
            let _ = painter.add(self.laid.shape(painter.pixels_per_point()));
        }
    }
}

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

/// Recessed rectangular bronze frame (4 mitered beveled walls surrounding an aperture).
pub fn recessed_casing(
    outer_hw: f32,
    outer_hh: f32,
    inner_hw: f32,
    inner_hh: f32,
    z_floor: f32,
    z_rim: f32,
    outer_bevel: f32,
) -> Model {
    let mut model = Model::default();
    let ob = outer_bevel
        .min((outer_hw - inner_hw) * 0.45)
        .min((outer_hh - inner_hh) * 0.45)
        .max(0.0);
    let top_n = Vec3::new(0.0, 0.0, 1.0);
    let ob_corners = [
        Vec3::new(-outer_hw, -outer_hh, z_floor),
        Vec3::new(outer_hw, -outer_hh, z_floor),
        Vec3::new(outer_hw, outer_hh, z_floor),
        Vec3::new(-outer_hw, outer_hh, z_floor),
    ];
    let rt_outer = [
        Vec3::new(-(outer_hw - ob), -(outer_hh - ob), z_rim),
        Vec3::new(outer_hw - ob, -(outer_hh - ob), z_rim),
        Vec3::new(outer_hw - ob, outer_hh - ob, z_rim),
        Vec3::new(-(outer_hw - ob), outer_hh - ob, z_rim),
    ];
    let rt_inner = [
        Vec3::new(-inner_hw, -inner_hh, z_rim),
        Vec3::new(inner_hw, -inner_hh, z_rim),
        Vec3::new(inner_hw, inner_hh, z_rim),
        Vec3::new(-inner_hw, inner_hh, z_rim),
    ];
    let fl_inner = [
        Vec3::new(-inner_hw, -inner_hh, z_floor),
        Vec3::new(inner_hw, -inner_hh, z_floor),
        Vec3::new(inner_hw, inner_hh, z_floor),
        Vec3::new(-inner_hw, inner_hh, z_floor),
    ];

    let dz = (z_rim - z_floor).max(0.001);
    let outer_ns = [
        Vec3::new(0.0, -dz, ob).normalized(),
        Vec3::new(dz, 0.0, ob).normalized(),
        Vec3::new(0.0, dz, ob).normalized(),
        Vec3::new(-dz, 0.0, ob).normalized(),
    ];
    let inner_ns = [
        Vec3::new(0.0, 1.0, 0.25).normalized(),
        Vec3::new(-1.0, 0.0, 0.25).normalized(),
        Vec3::new(0.0, -1.0, 0.25).normalized(),
        Vec3::new(1.0, 0.0, 0.25).normalized(),
    ];

    for i in 0..4 {
        let j = (i + 1) % 4;
        model.quad([
            Vertex::new(ob_corners[i], outer_ns[i]),
            Vertex::new(ob_corners[j], outer_ns[i]),
            Vertex::new(rt_outer[j], outer_ns[i]),
            Vertex::new(rt_outer[i], outer_ns[i]),
        ]);
        model.quad([
            Vertex::new(rt_outer[i], top_n),
            Vertex::new(rt_outer[j], top_n),
            Vertex::new(rt_inner[j], top_n),
            Vertex::new(rt_inner[i], top_n),
        ]);
        model.quad([
            Vertex::new(rt_inner[i], inner_ns[i]),
            Vertex::new(rt_inner[j], inner_ns[i]),
            Vertex::new(fl_inner[j], inner_ns[i]),
            Vertex::new(fl_inner[i], inner_ns[i]),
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

/// Gauge of a liner's sheet, how far its lip stands proud of what it lines,
/// the gap whatever abuts it leaves, the inside radius of its bends, and the
/// width of its open seam.
const GAUGE: f32 = 0.6;
const PROUD: f32 = 0.5;
const ABUT: f32 = 0.8;
const BEND: f32 = 0.7;
const SEAM: f32 = 0.6;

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
        }
    }

    /// A casing round a part of half-size `part` let into it.
    pub fn berthing(part: [f32; 2]) -> Self {
        Self {
            clear: part.map(|half| half + ABUT),
            gap: ABUT,
        }
    }

    /// A casing round an opening of half-size `clear`, in which what it
    /// holds stands free.
    pub const fn around(clear: [f32; 2]) -> Self {
        Self { clear, gap: ABUT }
    }

    /// A lining driven into a hole cut square to its outside, round an
    /// opening of half-size `clear` that a part moves through. Its flats
    /// bear on the sides of the hole, which shows only at its corners,
    /// behind the round bends of the sheet.
    pub const fn driven(clear: [f32; 2]) -> Self {
        Self { clear, gap: 0.0 }
    }

    /// Half-size of the part let into a casing.
    pub fn berth(self) -> [f32; 2] {
        self.clear.map(|half| half - ABUT)
    }

    /// Half-size of the hole cut to take it.
    pub fn hole(self) -> [f32; 2] {
        self.clear.map(|half| half + GAUGE + self.gap)
    }

    /// The standard mounting of a mechanism. The casing is fitted; a
    /// faceplate of `plate` is let into it, level with the surface; and a
    /// lining is driven into the aperture of half-size `aperture` through
    /// the middle of the faceplate, which whatever moves comes up through.
    pub fn faced(self, batch: &mut ForgeBatch, aperture: [f32; 2], plate: Material) {
        /// Break of the faceplate's edge.
        const BREAK: f32 = 0.4;
        self.fit(batch);
        let [wide, tall] = self.berth();
        batch.forge(&beveled_slab(0.0, 0.0, wide, tall, -1.0, 0.0, BREAK), plate);
        Self::driven(aperture).fit(batch);
    }

    /// Fit it about the batch's origin, in a hole through the surface at
    /// height 0.
    pub fn fit(self, batch: &mut ForgeBatch) {
        let [floor, lip] = self.dies();
        batch.shadow(&lip, 0.0, 150);
        batch.forge(&floor, finish::ABYSS);
        batch.forge(&lip, finish::SHEET);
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
        // The sheet's inner edge and the way out through it, from the seam at
        // the lower left. The first run comes up the left side from the full
        // depth of the corner; the last, along the bottom, stops a seam short
        // of it.
        let mut course = vec![([-wide, tall + GAUGE], [-1.0, 0.0])];
        for (centre, quarter) in [
            ([-wide + BEND, -tall + BEND], 2.0),
            ([wide - BEND, -tall + BEND], 3.0),
            ([wide - BEND, tall - BEND], 0.0),
        ] {
            for step in 0..=ARC {
                let (sine, cosine) = (FRAC_PI_2 * (quarter + step as f32 / ARC as f32)).sin_cos();
                course.push((
                    [centre[0] + BEND * cosine, centre[1] + BEND * sine],
                    [cosine, sine],
                ));
            }
        }
        course.push(([-wide + SEAM, tall], [0.0, 1.0]));
        let up = Vec3::new(0.0, 0.0, 1.0);
        let edge = |([x, y], [out, down]): ([f32; 2], [f32; 2]), reach: f32| {
            Vertex::new(Vec3::new(x + out * reach, y + down * reach, PROUD), up)
        };
        let mut model = Model::default();
        for pair in course.windows(2) {
            model.quad([
                edge(pair[0], 0.0),
                edge(pair[1], 0.0),
                edge(pair[1], GAUGE),
                edge(pair[0], GAUGE),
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
    let hub = vec2(hub[0], hub[1]);
    let count = outline.len();
    let at = |index: usize| {
        let [x, y] = outline[index % count];
        vec2(x, y)
    };
    // Each edge's normal must point into the metal, whichever way the
    // outline runs.
    let area: f32 = (0..count)
        .map(|index| at(index).x * at(index + 1).y - at(index + 1).x * at(index).y)
        .sum();
    let inward = |index: usize| {
        let edge = (at(index + 1) - at(index)).normalized();
        vec2(-edge.y, edge.x) * area.signum()
    };
    let inset = |index: usize| {
        let [before, after] = [inward(index + count - 1), inward(index)];
        at(index) + (before + after) * (bevel / (1.0 + before.dot(after)))
    };
    let face = |point: Vec2| Vertex::new(Vec3::new(point.x, point.y, brow), up);
    let mut model = Model::default();
    for index in 0..count {
        let [low, high] = [[at(index), at(index + 1)], [inset(index), inset(index + 1)]];
        model.triangle(face(hub), face(high[0]), face(high[1]));
        let outward = -inward(index);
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

/// Torus / cylindrical bezel ring in the x-y plane.
pub fn torus_ring(
    cx: f32,
    cy: f32,
    cz: f32,
    major_r: f32,
    minor_r: f32,
    maj_segs: usize,
    min_segs: usize,
) -> Model {
    let mut model = Model::default();
    for i in 0..maj_segs {
        let a0 = TAU * (i as f32) / (maj_segs as f32);
        let a1 = TAU * ((i + 1) as f32) / (maj_segs as f32);
        let (sa0, ca0) = a0.sin_cos();
        let (sa1, ca1) = a1.sin_cos();
        for j in 0..min_segs {
            let b0 = TAU * (j as f32) / (min_segs as f32);
            let b1 = TAU * ((j + 1) as f32) / (min_segs as f32);
            let (sb0, cb0) = b0.sin_cos();
            let (sb1, cb1) = b1.sin_cos();

            let pt = |ca: f32, sa: f32, cb: f32, sb: f32| {
                let r = major_r + minor_r * cb;
                let pos = Vec3::new(cx + r * ca, cy + r * sa, cz + minor_r * sb);
                let norm = Vec3::new(ca * cb, sa * cb, sb).normalized();
                Vertex::new(pos, norm)
            };
            model.quad([
                pt(ca0, sa0, cb0, sb0),
                pt(ca1, sa1, cb0, sb0),
                pt(ca1, sa1, cb1, sb1),
                pt(ca0, sa0, cb1, sb1),
            ]);
        }
    }
    model
}

/// Fluted cylindrical rotary knob with top bevel and rotating pointer rib.
pub fn fluted_knob(
    radius: f32,
    flute_depth: f32,
    z0: f32,
    z1: f32,
    flutes: usize,
    angle: f32,
) -> (Model, Model) {
    let mut body = Model::default();
    let segs = (flutes * 6).max(36);
    let bevel = 1.8_f32.min(radius * 0.16);
    let z_bevel = z1 - bevel * 0.7;
    let top_n = Vec3::new(0.0, 0.0, 1.0);
    let top_center = Vertex::new(Vec3::new(0.0, 0.0, z1), top_n);

    let radius_at = |theta: f32| -> f32 {
        let wave = ((theta - angle) * (flutes as f32)).cos();
        radius - flute_depth * (0.5 - 0.5 * wave)
    };
    let dr_dtheta = |theta: f32| -> f32 {
        let f = flutes as f32;
        -0.5 * flute_depth * f * ((theta - angle) * f).sin()
    };

    for i in 0..segs {
        let a0 = TAU * (i as f32) / (segs as f32);
        let a1 = TAU * ((i + 1) as f32) / (segs as f32);
        let r0 = radius_at(a0);
        let r1 = radius_at(a1);
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();

        let side_n = |c: f32, s: f32, r: f32, dr: f32| {
            let tx = dr * c - r * s;
            let ty = dr * s + r * c;
            Vec3::new(ty, -tx, 0.0).normalized()
        };
        let n0 = side_n(c0, s0, r0, dr_dtheta(a0));
        let n1 = side_n(c1, s1, r1, dr_dtheta(a1));

        let b0 = Vec3::new(r0 * c0, r0 * s0, z0);
        let b1 = Vec3::new(r1 * c1, r1 * s1, z0);
        let m0 = Vec3::new(r0 * c0, r0 * s0, z_bevel);
        let m1 = Vec3::new(r1 * c1, r1 * s1, z_bevel);
        let tr0 = (r0 - bevel).max(2.0);
        let tr1 = (r1 - bevel).max(2.0);
        let t0 = Vec3::new(tr0 * c0, tr0 * s0, z1);
        let t1 = Vec3::new(tr1 * c1, tr1 * s1, z1);

        body.quad([
            Vertex::new(b0, n0),
            Vertex::new(b1, n1),
            Vertex::new(m1, n1),
            Vertex::new(m0, n0),
        ]);
        let bn0 = (n0 * 0.72 + top_n * 0.72).normalized();
        let bn1 = (n1 * 0.72 + top_n * 0.72).normalized();
        body.quad([
            Vertex::new(m0, bn0),
            Vertex::new(m1, bn1),
            Vertex::new(t1, bn1),
            Vertex::new(t0, bn0),
        ]);
        body.triangle(top_center, Vertex::new(t0, top_n), Vertex::new(t1, top_n));
    }

    // Raised bright-cut pointer rib pointing along `angle` (0 = up / -y)
    let dir = Vec3::new(angle.sin(), -angle.cos(), 0.0);
    let inner = dir * (radius * 0.14) + Vec3::new(0.0, 0.0, z1 + 0.5);
    let outer = dir * (radius - bevel - 1.5) + Vec3::new(0.0, 0.0, z1 + 0.5);
    let pointer = cylinder_segment(inner, outer, 1.35, 1.05, 8);
    (body, pointer)
}

/// Rotate a model around an X-axis hinge line passing through `(0, pivot_y, pivot_z)`.
pub fn rotate_around_x_hinge(model: &Model, pivot_y: f32, pivot_z: f32, angle_rad: f32) -> Model {
    let (sa, ca) = angle_rad.sin_cos();
    model.transformed(
        |p| {
            let dy = p.y - pivot_y;
            let dz = p.z - pivot_z;
            Vec3::new(
                p.x,
                pivot_y + dy * ca - dz * sa,
                pivot_z + dy * sa + dz * ca,
            )
        },
        |n| Vec3::new(n.x, n.y * ca - n.z * sa, n.y * sa + n.z * ca).normalized(),
    )
}

/// Second-order spring-damper for physical widget motion.
#[derive(Clone, Copy, Debug)]
pub struct Spring1D {
    pub pos: f32,
    pub vel: f32,
    pub target: f32,
}

impl Spring1D {
    pub const fn resting(value: f32) -> Self {
        Self {
            pos: value,
            vel: 0.0,
            target: value,
        }
    }

    /// Advance with natural frequency `omega` and damping ratio `zeta`.
    /// Returns `true` while the mechanism is still settling.
    pub fn step(&mut self, dt: f32, omega: f32, zeta: f32) -> bool {
        let dt = dt.clamp(1.0 / 240.0, 1.0 / 24.0);
        let substeps = 2_u8;
        let h = dt / f32::from(substeps);
        for _ in 0..substeps {
            let accel = -omega * omega * (self.pos - self.target) - 2.0 * zeta * omega * self.vel;
            self.vel += accel * h;
            self.pos += self.vel * h;
        }
        if (self.pos - self.target).abs() < 0.0015 && self.vel.abs() < 0.004 {
            self.pos = self.target;
            self.vel = 0.0;
            false
        } else {
            true
        }
    }
}

/// High-frequency damped shudder for mechanical refusal (locked-out tap / hard stop).
#[derive(Clone, Copy, Debug, Default)]
pub struct RefusalShudder {
    pub timer: f32,
}

impl RefusalShudder {
    pub fn trigger(&mut self) {
        self.timer = 0.24;
    }

    pub fn offset(&mut self, dt: f32) -> (f32, bool) {
        if self.timer <= 0.0 {
            return (0.0, false);
        }
        self.timer = (self.timer - dt).max(0.0);
        let env = (self.timer / 0.24).powi(2);
        let dx = (self.timer * 88.0).sin() * 2.6 * env;
        (dx, self.timer > 0.0)
    }
}

pub fn frame_dt(ctx: &egui::Context) -> f32 {
    ctx.input(|i| i.stable_dt).clamp(1.0 / 240.0, 1.0 / 20.0)
}

/// Emit opposing tangential impulses on opposite flanks of a rotating dial.
pub fn swirl_wake(water: &mut Surface, center: Pos2, radius: f32, angular_delta: f32) {
    let mag = angular_delta.abs().clamp(0.05, 1.6);
    let sign = angular_delta.signum();
    let patch = Vec2::splat((radius * 0.72).clamp(10.0, 26.0));
    let top = Rect::from_center_size(center + vec2(0.0, -radius * 0.62), patch);
    let bot = Rect::from_center_size(center + vec2(0.0, radius * 0.62), patch);
    water.poke(top, Poke::slide(1.35 * mag, sign * 18.0 * mag));
    water.poke(bot, Poke::slide(1.35 * mag, -sign * 18.0 * mag));
}

/// Emit a tight concentric metallic pipe-tap refusal wave.
pub fn refusal_ping(water: &mut Surface, rect: Rect) {
    let tiny = Rect::from_center_size(rect.center(), Vec2::splat(10.0));
    water.poke(tiny, Poke::ring(1.65));
}

/// Paint engraved inscription text with a crisp 1px recessed soot keyline.
pub fn paint_engraved_text(
    painter: &Painter,
    center: Pos2,
    text: impl Into<String>,
    font: FontId,
    ink: Color32,
    soot: Color32,
) {
    let text = text.into();
    let galley_soot = painter.layout_no_wrap(text.clone(), font.clone(), soot);
    let galley_ink = painter.layout_no_wrap(text, font, ink);
    let origin = center - galley_ink.size() * 0.5;
    painter.galley(origin + vec2(0.0, 1.0), galley_soot, soot);
    painter.galley(origin, galley_ink, ink);
}

/// Milled 3D V-groove + bronze inlay rule (replacement for flat `ui.separator()`).
pub fn brass_rule(ui: &mut egui::Ui) {
    let width = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 10.0), egui::Sense::hover());
    let mut batch = ForgeBatch::new(rect.center());
    let hw = width * 0.5;
    let groove = floor_quad(hw, 1.8, -0.4);
    batch.forge(&groove, finish::ABYSS);
    let bar = beveled_slab(0.0, 0.0, (hw - 6.0).max(8.0), 1.35, -0.2, 1.1, 0.45);
    batch.shadow(&bar, -0.4, 150);
    batch.forge(&bar, finish::MACHINED);
    let rivet_l = sphere_dome(-(hw - 4.0), 0.0, 0.3, 2.2, 2.2, 1.4, 4, 8, true);
    let rivet_r = sphere_dome(hw - 4.0, 0.0, 0.3, 2.2, 2.2, 1.4, 4, 8, true);
    batch.forge(&rivet_l, finish::DARK);
    batch.forge(&rivet_r, finish::DARK);
    batch.paint(ui.painter());
}

/// Mitered 3D bronze corner brackets around a panel or floating frame.
pub fn paint_corner_brackets(
    painter: &Painter,
    rect: Rect,
    leg: f32,
    thickness: f32,
    active: bool,
) {
    let mat = if active {
        finish::GRIPPED
    } else {
        finish::CAST
    };
    let mut batch = ForgeBatch::new(rect.center());
    let hw = rect.width() * 0.5;
    let hh = rect.height() * 0.5;
    let t = thickness;
    for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let h_bar = beveled_slab(
            sx * (hw - leg * 0.5),
            sy * (hh - t * 0.5),
            leg * 0.5,
            t * 0.5,
            0.0,
            2.0,
            0.65,
        );
        let v_bar = beveled_slab(
            sx * (hw - t * 0.5),
            sy * (hh - leg * 0.5),
            t * 0.5,
            leg * 0.5,
            0.0,
            2.0,
            0.65,
        );
        let rivet = sphere_dome(
            sx * (hw - t * 0.55),
            sy * (hh - t * 0.55),
            2.0,
            1.5,
            1.5,
            1.1,
            4,
            8,
            true,
        );
        batch.shadow(&h_bar, -0.4, 160);
        batch.shadow(&v_bar, -0.4, 160);
        batch.forge(&h_bar, mat);
        batch.forge(&v_bar, mat);
        batch.forge(&rivet, finish::DARK);
    }
    batch.paint(painter);
}

/// Chamfered slate-and-bronze engraved inspection tag (experimental tooltip swatch).
pub fn paint_inspection_tag(
    painter: &Painter,
    center: Pos2,
    heading: &str,
    body: &str,
    style: &egui::Style,
) -> Rect {
    let head_font = TypeRole::Label.monospace(style);
    let body_font = TypeRole::Body.proportional(style);
    let head_g = painter.layout_no_wrap(heading.to_owned(), head_font, chrome::HOT);
    let body_g = painter.layout_no_wrap(body.to_owned(), body_font, chrome::TEXT);
    let w = head_g.size().x.max(body_g.size().x) + 28.0;
    let h = head_g.size().y + body_g.size().y + 20.0;
    let rect = Rect::from_center_size(center, vec2(w, h));
    let hw = w * 0.5;
    let hh = h * 0.5;

    let mut batch = ForgeBatch::new(center);
    let outer = beveled_slab(0.0, 0.0, hw, hh, 0.0, 2.6, 1.4);
    let well = floor_quad(hw - 3.0, hh - 3.0, 2.65);
    batch.shadow(&outer, -1.6, 195);
    batch.forge(&outer, finish::DARK);
    batch.forge(&well, finish::ABYSS);
    for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let pin = sphere_dome(
            sx * (hw - 5.5),
            sy * (hh - 5.5),
            2.65,
            1.3,
            1.3,
            0.9,
            3,
            6,
            true,
        );
        batch.forge(&pin, finish::MACHINED);
    }
    batch.paint(painter);

    let left = rect.left() + 14.0;
    painter.galley(pos2(left, rect.top() + 8.0), head_g, chrome::HOT);
    painter.galley(pos2(left, rect.top() + 24.0), body_g, chrome::TEXT);
    rect
}

/// Consistent dark bench bay for one swatch exhibit.
pub fn swatch_bay<R>(
    ui: &mut egui::Ui,
    title: &str,
    law: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    egui::Frame::new()
        .fill(chrome::SURFACE)
        .stroke(egui::Stroke::new(1.0, chrome::EDGE))
        .corner_radius(2)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let _ = ui.label(chrome::eyebrow(title));
            let _ = ui.label(chrome::muted(law));
            ui.add_space(10.0);
            add(ui)
        })
        .inner
}

/// Top heading for an atelier tab.
pub fn tab_heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    let _ = ui.label(chrome::title(title));
    let _ = ui.label(chrome::muted(subtitle));
    ui.add_space(10.0);
}
