//! The linear-light brass law under trial in the Foundry Optics Atelier. One
//! file serves the build-time atlas and the run-time relief, so a baked crown
//! and a mark struck into it answer the same light.
#![allow(
    dead_code,
    reason = "the build script and the library each use a part of one law"
)]

use std::f32::consts::TAU;

use brass_foundry::{EYE_Z, LIGHT_Y, LIGHT_Z, Vec3, Vertex};

/// How the tool that finished a face left its marks.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Grain {
    Isotropic,
    Horizontal,
    Vertical,
}

/// What surrounds the bench, as a mirror would show it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Room {
    Black,
    Overhead,
    Furnace,
}

/// An alloy: its diffuse body and its mirror tint, as sRGB.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Charge {
    pub(crate) body: [u8; 3],
    pub(crate) glint: [u8; 3],
}

/// One alloy, tool mark and room under trial.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Candidate {
    pub(crate) charge: Charge,
    pub(crate) grain: Grain,
    pub(crate) room: Room,
}

const CURRENT: Charge = Charge {
    body: [104, 86, 58],
    glint: [196, 170, 124],
};
const WARM: Charge = Charge {
    body: [119, 88, 42],
    glint: [220, 184, 104],
};
const YELLOW: Charge = Charge {
    body: [132, 99, 35],
    glint: [238, 202, 103],
};
const PALE: Charge = Charge {
    body: [153, 126, 66],
    glint: [247, 225, 156],
};

pub(crate) const CHARGES: [Charge; 4] = [CURRENT, WARM, YELLOW, PALE];
pub(crate) const GRAINS: [Grain; 3] = [Grain::Isotropic, Grain::Horizontal, Grain::Vertical];
pub(crate) const ROOMS: [Room; 3] = [Room::Black, Room::Overhead, Room::Furnace];
pub(crate) const CANDIDATE_COUNT: usize = CHARGES.len() * GRAINS.len() * ROOMS.len();

/// Every candidate, in atlas order.
pub(crate) fn candidates() -> impl Iterator<Item = Candidate> {
    CHARGES.into_iter().flat_map(|charge| {
        GRAINS.into_iter().flat_map(move |grain| {
            ROOMS.into_iter().map(move |room| Candidate {
                charge,
                grain,
                room,
            })
        })
    })
}

/// How much of each light reaches a point: the room as a diffuse sky, the
/// key, and the room as a mirror shows it.
#[derive(Clone, Copy)]
pub(crate) struct Sky {
    pub(crate) ambient: f32,
    pub(crate) key: f32,
    pub(crate) mirror: f32,
}

impl Sky {
    pub(crate) const OPEN: Self = Self {
        ambient: 1.0,
        key: 1.0,
        mirror: 1.0,
    };
}

/// Toward the fixed distant key.
pub(crate) fn key() -> Vec3 {
    Vec3::new(0.0, LIGHT_Y, LIGHT_Z)
}

/// Linear radiance a brass facet with normal `n` returns along `v`, before
/// exposure.
pub(crate) fn brass(n: Vec3, v: Vec3, candidate: Candidate, sky: Sky) -> [f32; 3] {
    let l = key();
    let h = (v + l).normalized();
    let ndl = n.dot(l).max(0.0);
    let ndv = n.dot(v).max(0.0);
    let base = candidate.charge.body.map(srgb_to_linear);
    let f0 = candidate.charge.glint.map(srgb_to_linear);
    let fresnel = f0.map(|channel| channel + (1.0 - channel) * (1.0 - ndv).powi(5));
    let lobe = specular_lobe(n, h, candidate.grain);
    let broad = n.dot(h).max(0.0).powf(7.0);
    let reflected = (n * (2.0 * ndv) - v).normalized();
    let room = room_radiance(reflected, candidate.room);
    std::array::from_fn(|channel| {
        let body = base[channel] * (0.035 * sky.ambient + 0.22 * ndl * sky.key);
        let key = fresnel[channel] * (0.10 * broad + 0.55 * lobe) * ndl * sky.key;
        let environment = fresnel[channel] * room[channel] * sky.mirror;
        body + key + environment
    })
}

/// The room's light on a matte face that looks at the eye: the radiance a
/// white card lying on the crown would return.
pub(crate) fn room_irradiance(room: Room) -> [f32; 3] {
    const RINGS: usize = 8;
    const SPOKES: usize = 16;
    let mut sum = [0.0; 3];
    for ring in 0..RINGS {
        // Equal steps of sin² weight every direction by its cosine.
        let sin = ((ring as f32 + 0.5) / RINGS as f32).sqrt();
        let cos = (1.0 - sin * sin).sqrt();
        for spoke in 0..SPOKES {
            let turn = TAU * (spoke as f32 + 0.5) / SPOKES as f32;
            let radiance = room_radiance(Vec3::new(sin * turn.cos(), sin * turn.sin(), cos), room);
            for channel in 0..3 {
                sum[channel] += radiance[channel];
            }
        }
    }
    sum.map(|channel| channel / (RINGS * SPOKES) as f32)
}

/// Expose linear radiance through the atelier's film; the result is linear
/// display light.
pub(crate) fn develop(radiance: [f32; 3], exposure: f32) -> [f32; 3] {
    radiance.map(|channel| filmic(1.25 * exposure * channel))
}

/// The baked response of one vertex.
pub(crate) fn linear_blinn(vertex: Vertex, candidate: Candidate, exposure: f32) -> [u8; 4] {
    let n = vertex.normal.normalized();
    let v = (Vec3::new(0.0, 0.0, EYE_Z) - vertex.position).normalized();
    let [r, g, b] = develop(brass(n, v, candidate, Sky::OPEN), exposure).map(linear_to_srgb);
    [r, g, b, 255]
}

fn specular_lobe(n: Vec3, h: Vec3, grain: Grain) -> f32 {
    let ndh = n.dot(h).max(0.0);
    let axis = match grain {
        Grain::Isotropic => return ndh.powf(28.0),
        Grain::Horizontal => Vec3::new(1.0, 0.0, 0.0),
        Grain::Vertical => Vec3::new(0.0, 1.0, 0.0),
    };
    let tangent = (axis - n * n.dot(axis)).normalized();
    let across = n.cross(tangent).normalized();
    let slope = (h.dot(tangent) / 0.48).powi(2) + (h.dot(across) / 0.16).powi(2);
    (-slope / ndh.powi(2).max(0.015)).exp()
}

/// Radiance arriving from the room along `r`.
fn room_radiance(r: Vec3, room: Room) -> [f32; 3] {
    match room {
        Room::Black => [0.0; 3],
        Room::Overhead => {
            let ceiling = smoothstep(0.02, 0.82, -r.y);
            let strip = gaussian((r.x - 0.56) / 0.14);
            let floor = smoothstep(0.10, 0.84, r.y);
            [
                0.30 * ceiling + 0.34 * strip + 0.025 * floor,
                0.22 * ceiling + 0.28 * strip + 0.020 * floor,
                0.12 * ceiling + 0.17 * strip + 0.025 * floor,
            ]
        }
        Room::Furnace => {
            let line = gaussian((r.y - 0.52) / 0.15) * gaussian((r.z - 0.24) / 0.34);
            let ember = gaussian((r.x + 0.34) / 0.30) * line;
            [
                0.62 * line + 0.22 * ember,
                0.17 * line + 0.045 * ember,
                0.018 * line,
            ]
        }
    }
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
