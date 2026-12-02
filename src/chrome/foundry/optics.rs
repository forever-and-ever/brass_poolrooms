//! The linear-light brass law under trial in the Foundry Optics Atelier: an
//! alloy, the finish its face was left with and the lights mixed over the
//! bench, seen by one eye at infinity. Every pressing answers this one law.

use std::f32::consts::TAU;

use brass_foundry::{LIGHT_Y, LIGHT_Z, Vec3};

/// Toward the eye, which stands at infinity straight in front.
pub(crate) const EYE: Vec3 = Vec3::new(0.0, 0.0, 1.0);
/// Roughness of the lobe a face answers a light with, at no polish and at a
/// full one, and the roughness the lobe's weight is quoted at.
const COARSEST: f32 = 0.45;
const FINEST: f32 = 0.09;
const REFERENCE: f32 = 0.267;
/// How much wider a full tooth spreads the lobe across the lay, and how much
/// it spreads a face that has none.
const SCORED: f32 = 0.30;
const PITTED: f32 = 0.15;

/// An alloy: its diffuse body and its mirror tint, as sRGB.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Charge {
    pub(crate) body: [u8; 3],
    pub(crate) glint: [u8; 3],
}

impl Charge {
    /// This alloy with its hue turned by `hue` radians toward green, its chroma
    /// scaled by `chroma` and its body's lightness by `value`. The glint
    /// follows the body's lightness half way: a darker brass still glints.
    pub(crate) fn tempered(self, hue: f32, chroma: f32, value: f32) -> Self {
        let temper = |srgb: [u8; 3], value: f32| {
            let [lightness, a, b] = oklab(srgb.map(srgb_to_linear));
            let (sin, cos) = hue.sin_cos();
            oklab_to_linear([
                lightness * value,
                chroma * (a * cos - b * sin),
                chroma * (a * sin + b * cos),
            ])
            .map(linear_to_srgb)
        };
        Self {
            body: temper(self.body, value),
            glint: temper(self.glint, 0.5 + 0.5 * value),
        }
    }
}

/// The direction a tool's scratches run across a face: a machinist's lay.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Lay {
    /// No direction: the pits of a tumbling barrel.
    Tumbled,
    /// Drawn across the face, along screen x.
    Across,
    /// Drawn down the face, along screen y.
    Down,
}

/// How a face was left, each quantity a percentage of its full measure.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Finish {
    pub(crate) lay: Lay,
    /// Depth of the scratches the lay is made of.
    pub(crate) tooth: u8,
    /// Fineness of the abrasive the face was last taken to.
    pub(crate) polish: u8,
    /// How far a hand-dressed face undulates out of flat.
    pub(crate) waviness: u8,
    /// Brown oxide grown over whatever handling has not kept bright.
    pub(crate) patina: u8,
}

/// The lights over the bench and the film's exposure, each a percentage of
/// its nominal strength.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Rig {
    /// The foundry's distant key, 60° above the top horizon.
    pub(crate) key: u8,
    /// A soft box low over the left: it grazes the face and lights only what
    /// stands out of it.
    pub(crate) rake: u8,
    /// A broad white card overhead, seen only in reflection.
    pub(crate) card: u8,
    /// A narrow upright strip to the right, seen only in reflection.
    pub(crate) strip: u8,
    /// A low hot line under the bottom horizon.
    pub(crate) furnace: u8,
    /// An even dim dome.
    pub(crate) fill: u8,
    pub(crate) exposure: u8,
}

/// One alloy, finish and rig under trial.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Candidate {
    pub(crate) charge: Charge,
    pub(crate) finish: Finish,
    pub(crate) rig: Rig,
}

/// How much of each light reaches a point: the room as a diffuse sky, each
/// distant lamp, and the room as a mirror shows it.
#[derive(Clone, Copy)]
pub(crate) struct Sky {
    pub(crate) open: f32,
    pub(crate) key: f32,
    pub(crate) rake: f32,
    pub(crate) mirror: f32,
}

impl Sky {
    pub(crate) const OPEN: Self = Self {
        open: 1.0,
        key: 1.0,
        rake: 1.0,
        mirror: 1.0,
    };
}

/// A percentage as a share.
pub(crate) fn share(percent: u8) -> f32 {
    f32::from(percent) / 100.0
}

/// Toward the fixed distant key.
pub(crate) const fn key() -> Vec3 {
    Vec3::new(0.0, LIGHT_Y, LIGHT_Z)
}

/// Toward the raking soft box: 25° above the face, 20° above the left
/// horizon.
pub(crate) const fn rake() -> Vec3 {
    Vec3::new(-0.852, -0.310, 0.423)
}

/// The distant lamps of `rig`: toward each, its strength and how much of it
/// `sky` lets through.
fn lamps(rig: Rig, sky: Sky) -> [(Vec3, f32); 2] {
    [
        (key(), share(rig.key) * sky.key),
        (rake(), share(rig.rake) * sky.rake),
    ]
}

/// Linear radiance a brass facet with normal `n` returns to the eye, before
/// exposure.
pub(crate) fn brass(n: Vec3, candidate: Candidate, sky: Sky) -> [f32; 3] {
    let Candidate {
        charge,
        finish,
        rig,
    } = candidate;
    let facing = n.z.max(0.0);
    let base = charge.body.map(srgb_to_linear);
    let fresnel = charge
        .glint
        .map(srgb_to_linear)
        .map(|channel| channel + (1.0 - channel) * (1.0 - facing).powi(5));
    let (mut scattered, mut gloss) = (0.0, 0.0);
    for (toward, strength) in lamps(rig, sky) {
        let lit = n.dot(toward).max(0.0) * strength;
        if lit > 0.0 {
            let half = (EYE + toward).normalized();
            scattered += lit;
            gloss += lit * (0.10 * n.dot(half).max(0.0).powf(7.0) + 0.55 * lobe(n, half, finish));
        }
    }
    // A finer polish scatters less of a lamp and mirrors more of it.
    let matte = 0.22 * (1.0 - 0.5 * share(finish.polish));
    let room = room_radiance(n * (2.0 * facing) - EYE, rig);
    std::array::from_fn(|channel| {
        base[channel] * (0.035 * sky.open + matte * scattered)
            + fresnel[channel] * (gloss + room[channel] * sky.mirror)
    })
}

/// Irradiance the distant lamps lay on a matte facet with normal `n`, in
/// the units the room's sky is measured in.
pub(crate) fn lamp_irradiance(n: Vec3, rig: Rig, sky: Sky) -> f32 {
    const LAMP: f32 = 0.58;
    lamps(rig, sky)
        .into_iter()
        .map(|(toward, strength)| LAMP * n.dot(toward).max(0.0) * strength)
        .sum()
}

/// The room's light on a matte face that looks at the eye: the radiance a
/// white card lying on the bench would return.
pub(crate) fn room_irradiance(rig: Rig) -> [f32; 3] {
    const RINGS: usize = 8;
    const SPOKES: usize = 16;
    let mut sum = [0.0; 3];
    for ring in 0..RINGS {
        // Equal steps of sin² weight every direction by its cosine.
        let sin = ((ring as f32 + 0.5) / RINGS as f32).sqrt();
        let cos = (1.0 - sin * sin).sqrt();
        for spoke in 0..SPOKES {
            let turn = TAU * (spoke as f32 + 0.5) / SPOKES as f32;
            let radiance = room_radiance(Vec3::new(sin * turn.cos(), sin * turn.sin(), cos), rig);
            for channel in 0..3 {
                sum[channel] += radiance[channel];
            }
        }
    }
    sum.map(|channel| channel / (RINGS * SPOKES) as f32)
}

/// Expose linear radiance through the atelier's film; the result is linear
/// display light.
pub(crate) fn develop(radiance: [f32; 3], rig: Rig) -> [f32; 3] {
    radiance.map(|channel| filmic(1.25 * share(rig.exposure) * channel))
}

/// The share of a lamp a facet mirrors to the eye when the lamp and the eye
/// bisect at `h`: broad on a coarse face, narrow and tall on a polished one,
/// and spread across the lay by the scratches that make it.
fn lobe(n: Vec3, h: Vec3, finish: Finish) -> f32 {
    let ndh = n.dot(h);
    if ndh <= 0.0 {
        return 0.0;
    }
    let fine = COARSEST * (FINEST / COARSEST).powf(share(finish.polish));
    let tooth = share(finish.tooth);
    let axis = match finish.lay {
        Lay::Tumbled => None,
        Lay::Across => Some(Vec3::new(1.0, 0.0, 0.0)),
        Lay::Down => Some(Vec3::new(0.0, 1.0, 0.0)),
    };
    let along = axis
        .map(|axis| axis - n * n.dot(axis))
        .filter(|along| along.length() > 1e-3)
        .map(Vec3::normalized);
    let (widths, slope) = if let Some(along) = along {
        let across = n.cross(along);
        let widths = [fine, fine + SCORED * tooth];
        (
            widths,
            (h.dot(along) / widths[0]).powi(2) + (h.dot(across) / widths[1]).powi(2),
        )
    } else {
        let width = fine + PITTED * tooth;
        ([width; 2], (1.0 - ndh * ndh) / (width * width))
    };
    (REFERENCE * REFERENCE / (widths[0] * widths[1])).powf(0.6) * (-slope / (ndh * ndh)).exp()
}

/// Radiance arriving from the room along `r`.
fn room_radiance(r: Vec3, rig: Rig) -> [f32; 3] {
    // Nothing of the room lies behind the bench.
    let above = smoothstep(-0.25, 0.10, r.z);
    let ceiling = share(rig.card) * above * smoothstep(0.02, 0.82, -r.y);
    let floor = share(rig.card) * above * smoothstep(0.10, 0.84, r.y);
    let strip = share(rig.strip) * above * gaussian((r.x - 0.56) / 0.14);
    let line = share(rig.furnace) * gaussian((r.y - 0.52) / 0.15) * gaussian((r.z - 0.24) / 0.34);
    let ember = gaussian((r.x + 0.34) / 0.30) * line;
    let dome = share(rig.fill) * above;
    let soft_box = share(rig.rake) * smoothstep(0.78, 0.97, r.dot(rake()));
    let white = 0.07 * dome + 0.40 * soft_box;
    [
        0.29 * ceiling + 0.34 * strip + 0.025 * floor + 0.62 * line + 0.22 * ember + white,
        0.25 * ceiling + 0.30 * strip + 0.020 * floor + 0.17 * line + 0.045 * ember + white,
        0.19 * ceiling + 0.23 * strip + 0.025 * floor + 0.018 * line + white,
    ]
}

pub(crate) fn srgb_to_linear(channel: u8) -> f32 {
    let encoded = f32::from(channel) / 255.0;
    if encoded <= 0.04045 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

pub(crate) fn linear_to_srgb(linear: f32) -> u8 {
    let encoded = if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Linear light as Oklab lightness and its two opponent axes.
fn oklab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let [l, m, s] = [
        0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b,
        0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b,
        0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b,
    ]
    .map(f32::cbrt);
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

fn oklab_to_linear([lightness, a, b]: [f32; 3]) -> [f32; 3] {
    let [l, m, s] = [
        lightness + 0.396_337_78 * a + 0.215_803_76 * b,
        lightness - 0.105_561_346 * a - 0.063_854_17 * b,
        lightness - 0.089_484_18 * a - 1.291_485_5 * b,
    ]
    .map(|root| root * root * root);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

fn filmic(x: f32) -> f32 {
    ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
}

fn gaussian(x: f32) -> f32 {
    (-0.5 * x * x).exp()
}

pub(crate) fn smoothstep(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
