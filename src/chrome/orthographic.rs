//! Assembly of baked parallel-camera meshes. Nothing here lights a solid.

use std::sync::Arc;

use brass_foundry::materials::ink;
use egui::{Color32, FontId, Galley, Mesh, Painter, Pos2, Vec2, vec2};

use super::ForgedMesh;

pub(super) fn lay(
    mesh: &mut Mesh,
    pose: ForgedMesh,
    origin: Pos2,
    scale: f32,
    place: impl Fn([f32; 2]) -> [f32; 2],
) {
    let base = mesh.vertices.len() as u32;
    for vertex in pose.vertices {
        let [x, y] = place(vertex.position);
        mesh.colored_vertex(origin + vec2(x, y) * scale, colour(vertex.color));
    }
    mesh.indices
        .extend(pose.indices.iter().map(|index| index + base));
}

pub(super) fn fixed(mesh: &mut Mesh, pose: ForgedMesh, origin: Pos2, scale: f32) {
    lay(mesh, pose, origin, scale, std::convert::identity);
}

const fn colour([r, g, b, a]: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied_const(r, g, b, a)
}

/// Stamped type fitted into the rigid plaque ends. Only the span between
/// the ends may grow with the legend.
pub(super) struct Plaque {
    stamp: Arc<Galley>,
    lip: Arc<Galley>,
}

impl Plaque {
    pub(super) fn new(painter: &Painter, legend: &str, font: FontId) -> Self {
        let stamp = painter.layout_no_wrap(legend.to_owned(), font.clone(), colour(ink::STAMP));
        let lip = painter.layout_no_wrap(legend.to_owned(), font, colour(ink::STAMP_LIP));
        Self { stamp, lip }
    }

    pub(super) fn size(&self) -> Vec2 {
        self.stamp.size()
    }

    pub(super) fn stamp(&self, painter: &Painter, center: Pos2) {
        let origin = center - self.size() * 0.5;
        painter.galley(
            origin + vec2(0.0, 1.0),
            self.lip.clone(),
            colour(ink::STAMP_LIP),
        );
        painter.galley(origin, self.stamp.clone(), colour(ink::STAMP));
    }
}
