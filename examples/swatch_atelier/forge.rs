//! Shared 3D foundry solid-geometry builders, experimental semantic materials,
//! spring kinematics, and architectural trim for the Poolrooms Swatch Atelier.
//!
//! Every 3D swatch here is real coherent x-y-z geometry projected, illuminated,
//! and shadow-cast through `brass_foundry` under the single Poolrooms 60° key
//! light `L = (0, -1/2, sqrt(3)/2)`.

use std::{
    cell::RefCell,
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
    rc::Rc,
};

use brass_foundry::{
    HALF_Y, HALF_Z, LIGHT_Y, LIGHT_Z, METAL_SHINE, MIRROR_SHINE, Model, Pixel, Vec3, Vertex,
    compile_with, darkened_lit, lit, polished_lit, shadow,
};
use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, Color32, FontId, Painter, Pos2, Rect, Shape, Vec2, pos2, vec2},
    water::{Poke, Surface},
};

/// Canonical semantic rough-enamel pigments (steep engraving floor + soot keyline).
pub const ENAMEL_DANGER: [f32; 3] = [212.0, 74.0, 40.0];
pub const ENAMEL_LOVE: [f32; 3] = [191.0, 61.0, 105.0];
pub const ENAMEL_CAUTION: [f32; 3] = [218.0, 152.0, 46.0];
pub const ENAMEL_OPTIMAL: [f32; 3] = [74.0, 156.0, 110.0];
pub const ENAMEL_COBALT: [f32; 3] = [78.0, 126.0, 176.0];
pub const ENAMEL_BONE: [f32; 3] = [220.0, 210.0, 190.0];
pub const ENAMEL_SOOT: [f32; 3] = [24.0, 22.0, 20.0];

/// Physical material laws sharing the Poolrooms key light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Material {
    /// Bare machined bronze (production actuator charge).
    Bronze(f32),
    /// Work-darkened bronze (production casing charge).
    Darkened(f32),
    /// Mirror-polished ceremonial bronze (`LonginusCursor` charge).
    Polished,
    /// Blued / blackened tool steel for structural shafts, rails, and rivets.
    BluedSteel(f32),
    /// Oxidized verdigris patina over bronze; `age` in `0.0..=1.0`.
    Verdigris { age: f32, exposure: f32 },
    /// Warm satin bone enamel for high-contrast instrument faces.
    BoneEnamel(f32),
    /// Oil-rubbed pewter / gunmetal for quiet secondary hardware.
    Pewter(f32),
    /// Faceted or domed optical glass cabochon with internal luminous core.
    JewelGlass { tint: [f32; 3], glow: f32 },
    /// Matte rough enamel paint with deterministic grain.
    RoughEnamel { albedo: [f32; 3], seed: u32 },
    /// Clear optical crystal seated at height `seat`: Beer-Lambert body tint
    /// by its local thickness, and the key light mirrored at fraction
    /// `mirror` from whichever faces return it to the eye.
    Crystal { seat: f32, mirror: f32 },
    /// Optical black interior cavity.
    Abyss,
}

impl Material {
    pub fn shade(self, vertex: Vertex) -> [u8; 4] {
        match self {
            Self::Bronze(exposure) => lit(vertex, exposure),
            Self::Darkened(exposure) => darkened_lit(vertex, exposure),
            Self::Polished => polished_lit(vertex),
            Self::BluedSteel(exposure) => shade_blued_steel(vertex, exposure),
            Self::Verdigris { age, exposure } => shade_verdigris(vertex, age, exposure),
            Self::BoneEnamel(exposure) => shade_bone_enamel(vertex, exposure),
            Self::Pewter(exposure) => shade_pewter(vertex, exposure),
            Self::JewelGlass { tint, glow } => shade_jewel_glass(vertex, tint, glow),
            Self::RoughEnamel { albedo, seed } => shade_rough_enamel(vertex, albedo, seed),
            Self::Crystal { seat, mirror } => shade_crystal(vertex, seat, mirror),
            Self::Abyss => [3, 3, 4, 255],
        }
    }
}

fn light_terms(normal: Vec3) -> (f32, f32, f32) {
    let n = normal.normalized();
    let ndl = (n.y * LIGHT_Y + n.z * LIGHT_Z).max(0.0);
    let ndh = (n.y * HALF_Y + n.z * HALF_Z).max(0.0);
    let view = n.z.clamp(0.0, 1.0);
    (ndl, ndh, view)
}

fn clamp_u8(v: f32) -> u8 {
    v.clamp(0.0, 255.0).round() as u8
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn spatial_hash(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let xi = (x * 7.3).floor() as i32;
    let yi = (y * 7.3).floor() as i32;
    let zi = (z * 7.3).floor() as i32;
    let mut h = (xi as u32).wrapping_mul(0x9E37_79B1)
        ^ (yi as u32).wrapping_mul(0x85EB_CA77)
        ^ (zi as u32).wrapping_mul(0xC2B2_AE3D)
        ^ seed.wrapping_mul(0x27D4_EB2D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

fn shade_blued_steel(vertex: Vertex, exposure: f32) -> [u8; 4] {
    let (ndl, ndh, _) = light_terms(vertex.normal);
    let spec_broad = ndh.powf(18.0) * 0.24;
    let spec_sharp = ndh.powf(76.0) * 0.82;
    let tone = ((0.12 + 0.34 * ndl + spec_broad + spec_sharp) * exposure).clamp(0.0, 1.0);
    let shadow_c = [16.0, 20.0, 28.0];
    let body_c = [46.0, 56.0, 74.0];
    let glint_c = [152.0, 174.0, 204.0];
    let rgb = if tone < 0.55 {
        lerp3(shadow_c, body_c, tone / 0.55)
    } else {
        lerp3(body_c, glint_c, (tone - 0.55) / 0.45)
    };
    [clamp_u8(rgb[0]), clamp_u8(rgb[1]), clamp_u8(rgb[2]), 255]
}

fn shade_verdigris(vertex: Vertex, age: f32, exposure: f32) -> [u8; 4] {
    let base = lit(vertex, exposure);
    let age = age.clamp(0.0, 1.0);
    if age <= 0.001 {
        return base;
    }
    let (ndl, ndh, view) = light_terms(vertex.normal);
    let grain = spatial_hash(vertex.position.x, vertex.position.y, vertex.position.z, 73);
    let rubbed = (ndh.powf(10.0) * 0.65 + (1.0 - view) * 0.35).clamp(0.0, 1.0);
    let shelter = (1.0 - rubbed * 0.72) * (0.55 + 0.45 * grain);
    let coat = (age * (0.38 + 0.82 * shelter)).clamp(0.0, 0.92);
    let patina_lit = (0.28 + 0.62 * ndl + 0.06 * ndh.powf(6.0)) * exposure;
    let patina_dark = [30.0, 54.0, 48.0];
    let patina_bright = [98.0, 152.0, 134.0];
    let patina_rgb = lerp3(patina_dark, patina_bright, patina_lit.clamp(0.0, 1.0));
    let base_rgb = [f32::from(base[0]), f32::from(base[1]), f32::from(base[2])];
    let rgb = lerp3(base_rgb, patina_rgb, coat);
    [clamp_u8(rgb[0]), clamp_u8(rgb[1]), clamp_u8(rgb[2]), 255]
}

fn shade_bone_enamel(vertex: Vertex, exposure: f32) -> [u8; 4] {
    let (ndl, ndh, _) = light_terms(vertex.normal);
    let diffuse = 0.56 + 0.40 * ndl;
    let satin = ndh.powf(24.0) * 0.16;
    let k = (diffuse + satin) * exposure;
    let base = [212.0, 200.0, 178.0];
    let warm_hi = [244.0, 236.0, 218.0];
    let rgb = lerp3(
        [base[0] * 0.42, base[1] * 0.40, base[2] * 0.36],
        warm_hi,
        k.clamp(0.0, 1.0),
    );
    [clamp_u8(rgb[0]), clamp_u8(rgb[1]), clamp_u8(rgb[2]), 255]
}

fn shade_pewter(vertex: Vertex, exposure: f32) -> [u8; 4] {
    let (ndl, ndh, _) = light_terms(vertex.normal);
    let tone = ((0.16 + 0.42 * ndl + 0.38 * ndh.powf(METAL_SHINE)) * exposure).clamp(0.0, 1.0);
    let shadow_c = [24.0, 24.0, 23.0];
    let body_c = [78.0, 77.0, 72.0];
    let glint_c = [166.0, 162.0, 152.0];
    let rgb = if tone < 0.55 {
        lerp3(shadow_c, body_c, tone / 0.55)
    } else {
        lerp3(body_c, glint_c, (tone - 0.55) / 0.45)
    };
    [clamp_u8(rgb[0]), clamp_u8(rgb[1]), clamp_u8(rgb[2]), 255]
}

fn shade_jewel_glass(vertex: Vertex, tint: [f32; 3], glow: f32) -> [u8; 4] {
    let (ndl, ndh, view) = light_terms(vertex.normal);
    let glow = glow.clamp(0.0, 1.5);
    let fresnel = (1.0 - view).powf(2.4);
    let core = view.powf(1.35) * (0.22 + 0.92 * glow);
    let oil_dark = [tint[0] * 0.14, tint[1] * 0.13, tint[2] * 0.12];
    let body = lerp3(oil_dark, tint, (0.18 + core + 0.18 * ndl).clamp(0.0, 1.0));
    let glint = ndh.powf(MIRROR_SHINE) * 1.15;
    let rim = fresnel * (0.16 + 0.25 * glow);
    let hot_core = (view.powf(3.2) * glow * 0.55).clamp(0.0, 0.7);
    let r = body[0] + hot_core * (255.0 - body[0]) + glint * 245.0 + rim * 120.0;
    let g = body[1] + hot_core * (242.0 - body[1]) + glint * 238.0 + rim * 105.0;
    let b = body[2] + hot_core * (215.0 - body[2]) + glint * 212.0 + rim * 85.0;
    [clamp_u8(r), clamp_u8(g), clamp_u8(b), 255]
}

fn shade_rough_enamel(vertex: Vertex, albedo: [f32; 3], seed: u32) -> [u8; 4] {
    let (ndl, ndh, _) = light_terms(vertex.normal);
    let grain = (spatial_hash(
        vertex.position.x,
        vertex.position.y,
        vertex.position.z,
        seed,
    ) - 0.5)
        * 0.14;
    let shade = (0.42 + 0.52 * ndl + 0.05 * ndh.powf(8.0) + grain).clamp(0.18, 1.15);
    [
        clamp_u8(albedo[0] * shade),
        clamp_u8(albedo[1] * shade),
        clamp_u8(albedo[2] * shade),
        255,
    ]
}

/// Absorption per point of crystal traversed, and the exposure of the key
/// light's mirror image; the eye's response to it saturates.
const CRYSTAL_ABSORPTION: f32 = 0.016;
const KEY_BRILLIANCE: f32 = 13.0;

fn shade_crystal(vertex: Vertex, seat: f32, mirror: f32) -> [u8; 4] {
    let (_, ndh, _) = light_terms(vertex.normal);
    let body = 1.0 - (-CRYSTAL_ABSORPTION * (vertex.position.z - seat).max(0.0)).exp();
    let sheen = 1.0 - (-KEY_BRILLIANCE * mirror * ndh.powf(MIRROR_SHINE)).exp();
    let veil = sheen + body * (1.0 - sheen);
    let rgb = lerp3(
        [170.0, 214.0, 212.0],
        [255.0, 250.0, 238.0],
        sheen / veil.max(1e-4),
    );
    [
        clamp_u8(rgb[0]),
        clamp_u8(rgb[1]),
        clamp_u8(rgb[2]),
        clamp_u8(veil * 255.0),
    ]
}

/// What the anvil makes of a die.
#[derive(Clone, Copy, PartialEq)]
pub enum Forging {
    /// The die lit under a material law.
    Lit(Material),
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

/// One forging: projected, shaded, feathered, and ready to lay at any origin
/// and scale.
pub struct Forged {
    vertices: Vec<Struck>,
    indices: Vec<u32>,
}

impl Forged {
    fn new(model: &Model, forging: Forging) -> Self {
        let mesh = match forging {
            Forging::Lit(material) => compile_with(model, |vertex| material.shade(vertex)),
            Forging::Shadow { receiver, alpha } => shadow(model, receiver, alpha),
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

/// True 3D welded-wire Lockout Grille sitting in the hand volume above a control.
pub fn lockout_grille_3d(
    hw: f32,
    hh: f32,
    z_posts: f32,
    z_wire: f32,
    cols: usize,
    rows: usize,
    wire_r: f32,
) -> Model {
    let mut model = Model::default();
    let frame = [
        Vec3::new(-hw, -hh, z_wire),
        Vec3::new(hw, -hh, z_wire),
        Vec3::new(hw, hh, z_wire),
        Vec3::new(-hw, hh, z_wire),
    ];
    for i in 0..4 {
        let j = (i + 1) % 4;
        model.append(cylinder_segment(frame[i], frame[j], wire_r, wire_r, 6));
        let post_base = Vec3::new(frame[i].x, frame[i].y, z_posts);
        model.append(cylinder_segment(
            post_base,
            frame[i],
            wire_r * 0.9,
            wire_r * 0.9,
            6,
        ));
    }
    for c in 1..cols {
        let t = (c as f32) / (cols as f32);
        let x = -hw + 2.0 * hw * t;
        model.append(cylinder_segment(
            Vec3::new(x, -hh, z_wire),
            Vec3::new(x, hh, z_wire),
            wire_r * 0.85,
            wire_r * 0.85,
            6,
        ));
    }
    for r in 1..rows {
        let t = (r as f32) / (rows as f32);
        let y = -hh + 2.0 * hh * t;
        model.append(cylinder_segment(
            Vec3::new(-hw, y, z_wire + wire_r * 0.35),
            Vec3::new(hw, y, z_wire + wire_r * 0.35),
            wire_r * 0.85,
            wire_r * 0.85,
            6,
        ));
    }
    for c in 1..cols {
        let x = -hw + 2.0 * hw * (c as f32) / (cols as f32);
        for r in 1..rows {
            let y = -hh + 2.0 * hh * (r as f32) / (rows as f32);
            model.append(sphere_dome(
                x,
                y,
                z_wire + wire_r * 0.25,
                wire_r * 1.15,
                wire_r * 1.15,
                wire_r * 1.15,
                3,
                6,
                true,
            ));
        }
    }
    model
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
    batch.forge(&groove, Material::Abyss);
    let bar = beveled_slab(0.0, 0.0, (hw - 6.0).max(8.0), 1.35, -0.2, 1.1, 0.45);
    batch.shadow(&bar, -0.4, 150);
    batch.forge(&bar, Material::Bronze(0.95));
    let rivet_l = sphere_dome(-(hw - 4.0), 0.0, 0.3, 2.2, 2.2, 1.4, 4, 8, true);
    let rivet_r = sphere_dome(hw - 4.0, 0.0, 0.3, 2.2, 2.2, 1.4, 4, 8, true);
    batch.forge(&rivet_l, Material::BluedSteel(1.0));
    batch.forge(&rivet_r, Material::BluedSteel(1.0));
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
        Material::Bronze(1.12)
    } else {
        Material::Darkened(1.05)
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
        batch.forge(&rivet, Material::BluedSteel(1.15));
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
    batch.forge(&outer, Material::Darkened(1.1));
    batch.forge(&well, Material::Abyss);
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
        batch.forge(&pin, Material::Bronze(1.1));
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
