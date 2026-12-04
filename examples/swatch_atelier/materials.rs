//! The atelier's one table of materials: the laws by which a surface answers
//! the key light, the finishes named on those laws, and the inks laid flat. A
//! bench asks for a finish or an ink by name and carries no colour or exposure
//! of its own, so a change of material or of lighting is made here alone.

use brass_foundry::{
    HALF_Y, HALF_Z, LIGHT_Y, LIGHT_Z, METAL_SHINE, MIRROR_SHINE, Vec3, Vertex, darkened_lit, lit,
    materials::{Finish, finish as stock_finish},
    polished_lit,
};
use brass_poolrooms::egui::Color32;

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
    /// A finish from the common orthographic foundry table.
    Stock(Finish),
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
}

impl Material {
    /// What an eye at infinity, straight above, receives from `vertex`.
    pub fn shade(self, vertex: Vertex) -> [u8; 4] {
        match self {
            Self::Stock(finish) => finish.shade(vertex),
            Self::Bronze(exposure) => bronze(vertex, exposure),
            Self::Darkened(exposure) => darkened_lit(beneath(vertex), exposure),
            Self::Polished => polished_lit(beneath(vertex)),
            Self::BluedSteel(exposure) => BLUED_STEEL.shade(vertex, exposure),
            Self::Verdigris { age, exposure } => shade_verdigris(vertex, age, exposure),
            Self::BoneEnamel(exposure) => shade_bone_enamel(vertex, exposure),
            Self::Pewter(exposure) => PEWTER.shade(vertex, exposure),
            Self::JewelGlass { tint, glow } => shade_jewel_glass(vertex, tint, glow),
            Self::RoughEnamel { albedo, seed } => shade_rough_enamel(vertex, albedo, seed),
            Self::Crystal { seat, mirror } => shade_crystal(vertex, seat, mirror),
        }
    }
}

const ABYSS: [u8; 4] = brass_foundry::materials::ink::ABYSS;

/// The foundry lights a vertex for a point eye over its die's origin. Straight
/// beneath that eye the sightline is the atelier's parallel one, so every
/// vertex is lit as though it stood there.
fn beneath(vertex: Vertex) -> Vertex {
    Vertex::new(Vec3::ZERO, vertex.normal)
}

fn bronze(vertex: Vertex, exposure: f32) -> [u8; 4] {
    lit(beneath(vertex), exposure)
}

/// A metal the foundry does not charge: the colours it runs through from
/// shadow by way of its body to its glint, and how strongly it answers the
/// key light around it, across it, and in each of two mirror lobes of
/// `[weight, shine]`.
struct Metal {
    charge: [[f32; 3]; 3],
    ambient: f32,
    diffuse: f32,
    lobes: [[f32; 2]; 2],
}

/// Tone at which a metal's charge passes from its body toward its glint.
const KNEE: f32 = 0.55;

const BLUED_STEEL: Metal = Metal {
    charge: [
        [16.0, 20.0, 28.0],
        [46.0, 56.0, 74.0],
        [152.0, 174.0, 204.0],
    ],
    ambient: 0.12,
    diffuse: 0.34,
    lobes: [[0.24, 18.0], [0.82, 76.0]],
};

const PEWTER: Metal = Metal {
    charge: [
        [24.0, 24.0, 23.0],
        [78.0, 77.0, 72.0],
        [166.0, 162.0, 152.0],
    ],
    ambient: 0.16,
    diffuse: 0.42,
    lobes: [[0.38, METAL_SHINE], [0.0, 1.0]],
};

impl Metal {
    fn shade(&self, vertex: Vertex, exposure: f32) -> [u8; 4] {
        let (ndl, ndh, _) = light_terms(vertex.normal);
        let mirrored: f32 = self
            .lobes
            .iter()
            .map(|[weight, shine]| weight * ndh.powf(*shine))
            .sum();
        let tone = ((self.ambient + self.diffuse * ndl + mirrored) * exposure).clamp(0.0, 1.0);
        let [shadow, body, glint] = self.charge;
        let rgb = if tone < KNEE {
            lerp3(shadow, body, tone / KNEE)
        } else {
            lerp3(body, glint, (tone - KNEE) / (1.0 - KNEE))
        };
        [clamp_u8(rgb[0]), clamp_u8(rgb[1]), clamp_u8(rgb[2]), 255]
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

fn shade_verdigris(vertex: Vertex, age: f32, exposure: f32) -> [u8; 4] {
    let base = bronze(vertex, exposure);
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

/// The finishes a bench asks for.
pub mod finish {
    use super::{ENAMEL_CAUTION, ENAMEL_SOOT, Material, stock_finish};

    /// Cast and work-darkened: bedplates, escutcheons, faceplates.
    pub const CAST: Material = Material::Stock(stock_finish::CAST);
    /// Darkened stock standing on brighter metal: ways, rings, guards,
    /// carriers, and the fasteners in bright parts.
    pub const DARK: Material = Material::Stock(stock_finish::DARK);
    /// Darkened stock under a hand.
    pub const DARK_GRIPPED: Material = Material::Stock(stock_finish::DARK_GRIPPED);
    /// Bare machined bronze: whatever moves or is handled, what frames it,
    /// and the fasteners in dark parts.
    pub const MACHINED: Material = Material::Stock(stock_finish::MACHINED);
    /// Machined bronze under a hand.
    pub const GRIPPED: Material = Material::Stock(stock_finish::GRIPPED);
    /// Rolled sheet left bare: grips.
    pub const STRAP: Material = Material::Stock(stock_finish::STRAP);
    /// Rolled sheet, blacked: liners, darker than whatever they line.
    pub const SHEET: Material = Material::Stock(stock_finish::SHEET);
    /// Bone enamel: a light bed.
    pub const BONE: Material = Material::BoneEnamel(1.0);
    /// Caution enamel, and the soot enamel it is hatched across: the ends of
    /// a range, on a part that turns.
    pub const CAUTION: Material = Material::RoughEnamel {
        albedo: ENAMEL_CAUTION,
        seed: 61,
    };
    pub const SOOT: Material = Material::RoughEnamel {
        albedo: ENAMEL_SOOT,
        seed: 67,
    };
    /// The inside of anything open.
    pub const ABYSS: Material = Material::Stock(stock_finish::ABYSS);
}

/// The inks laid flat: legends, and what lies in a bed.
pub mod ink {
    use super::{Color32, ENAMEL_CAUTION, ENAMEL_SOOT};
    use brass_foundry::materials::ink::{STAMP as STAMP_RGBA, STAMP_LIP as LIP_RGBA};

    const fn flat([r, g, b]: [f32; 3]) -> Color32 {
        Color32::from_rgb(r as u8, g as u8, b as u8)
    }

    /// A legend stamped into bright metal, and the lit lip of its stamping.
    pub const STAMP: Color32 = Color32::from_rgb(STAMP_RGBA[0], STAMP_RGBA[1], STAMP_RGBA[2]);
    pub const STAMP_LIP: Color32 =
        Color32::from_rgba_unmultiplied_const(LIP_RGBA[0], LIP_RGBA[1], LIP_RGBA[2], LIP_RGBA[3]);
    /// The soot keyline under an engraved legend.
    pub const KEYLINE: Color32 = Color32::from_rgb(8, 7, 6);
    /// Soot ink on a light bed, with its faint second line and its rules.
    pub const SOOT: Color32 = flat(ENAMEL_SOOT);
    pub const SOOT_FAINT: Color32 = Color32::from_rgb(98, 88, 74);
    pub const SOOT_RULE: Color32 = Color32::from_rgb(150, 140, 122);
    /// Caution enamel hatched across a siding.
    pub const HAZARD: Color32 = flat(ENAMEL_CAUTION);
    /// An unlit bed.
    pub const ABYSS: Color32 = Color32::from_rgb(super::ABYSS[0], super::ABYSS[1], super::ABYSS[2]);
    /// Lamplight under a stencil.
    pub const LAMP: Color32 = Color32::from_rgb(255, 186, 104);
}
