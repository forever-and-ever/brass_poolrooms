//! Geometric optics of the runner's crystal. Every rim facet is a wedge
//! prism over the engraved bed, so it shows the engraving displaced by the
//! exact Snell-law bend of its own sightline.

use brass_foundry::{EYE_Z, Vec3};

/// Refractive index of the runner's sapphire crystal. Sapphire stays visibly
/// refractive under water, where crown glass all but vanishes.
pub const SAPPHIRE: f32 = 1.77;
pub const WATER: f32 = 1.333;
pub const AIR: f32 = 1.0;

/// Bend unit sightline `ray` through a surface whose unit `normal` opposes
/// it. `ratio` is the incident index over the transmitted one; `None` is
/// total internal reflection.
fn refract(ray: Vec3, normal: Vec3, ratio: f32) -> Option<Vec3> {
    let cosine = -ray.dot(normal);
    let sine_squared = ratio * ratio * (1.0 - cosine * cosine);
    (sine_squared <= 1.0)
        .then(|| ray * ratio + normal * (ratio * cosine - (1.0 - sine_squared).sqrt()))
}

/// A crystal lying parallel to the bed, described by what light meets.
#[derive(Clone, Copy)]
pub struct Crystal {
    /// Index of the crystal over the index of the medium around it.
    pub index: f32,
    /// Height of the flat underside above the bed.
    pub seat: f32,
}

impl Crystal {
    /// Fraction of the key light a face mirrors at normal incidence.
    pub fn mirror(self) -> f32 {
        ((self.index - 1.0) / (self.index + 1.0)).powi(2)
    }

    /// How far, in the rail frame, the bed appears displaced through the face
    /// at `point` with outward unit `normal`: where the bare sightline lands,
    /// less where the refracted one does. The eye is the pushbroom's, directly
    /// above the point's own station.
    pub fn shift(self, point: Vec3, normal: Vec3) -> Option<[f32; 2]> {
        let ray = (point - Vec3::new(point.x, 0.0, EYE_Z)).normalized();
        let within = refract(ray, normal, 1.0 / self.index)?;
        let underside = point + within * ((self.seat - point.z) / within.z);
        let below = refract(within, Vec3::new(0.0, 0.0, 1.0), self.index)?;
        let landing = underside + below * (-underside.z / below.z);
        let bare = point + ray * (-point.z / ray.z);
        Some([bare.x - landing.x, bare.y - landing.y])
    }
}
