//! Compile orthographic machine poses with the common foundry.

use std::io::{self, Write};

use brass_foundry::{
    Camera, Mesh, Model, RustReach, emit_rust,
    materials::{Finish, finish},
    stock::{Liner, SHADE, Wrought, beveled_slab, plaque},
};

#[derive(Default)]
pub(super) struct Pose(Mesh);

impl Pose {
    fn lay(&mut self, mesh: &Mesh) {
        for triangle in mesh.indices().as_chunks::<3>().0 {
            self.0
                .triangle(triangle.map(|index| mesh.vertices()[index as usize]));
        }
    }

    pub(super) fn forge(&mut self, die: &Model, finish: Finish) {
        self.lay(&Camera::Parallel.compile(die, |vertex| finish.shade(vertex)));
    }

    pub(super) fn sink(&mut self, die: &Model, finish: Finish, fathom: f32) {
        self.lay(&Camera::Parallel.compile(die, |vertex| {
            let reach = (1.0 + vertex.position.z / fathom).clamp(0.0, 1.0);
            let [lit, dark] = [finish.shade(vertex), finish::ABYSS.shade(vertex)];
            std::array::from_fn(|channel| {
                let [lit, dark] = [lit, dark].map(|shade| f32::from(shade[channel]));
                (dark + (lit - dark) * reach).round() as u8
            })
        }));
    }

    pub(super) fn shadow(&mut self, die: &Model, alpha: u8) {
        self.lay(&Camera::Parallel.shadow(die, 0.0, alpha));
    }

    pub(super) fn liner(&mut self, liner: Liner) {
        let [floor, lip] = liner.dies();
        self.shadow(&lip, 150);
        self.forge(&floor, finish::ABYSS);
        self.forge(&lip, finish::SHEET);
    }

    pub(super) fn face(&mut self, casing: Liner, aperture: [f32; 2]) {
        let [wide, tall] = casing.berth();
        self.liner(casing);
        self.forge(
            &beveled_slab(0.0, 0.0, wide, tall, -1.0, 0.0, 0.4),
            finish::CAST,
        );
        self.liner(Liner::driven(aperture));
    }

    pub(super) fn grille_shadow(&mut self, grille: &Wrought) {
        self.shadow(&grille.mesh, SHADE);
    }

    pub(super) fn grille(&mut self, grille: &Wrought) {
        self.forge(&grille.mesh, finish::MACHINED);
        self.forge(&grille.welds, finish::DARK);
        self.forge(&grille.fasteners, grille.stud);
    }

    pub(super) fn plaque(&mut self, half: f32, outline: &[[f32; 2]]) {
        let die = plaque::die(outline);
        self.shadow(&die, 140);
        self.forge(&die, finish::MACHINED);
        for end in [-1.0, 1.0] {
            self.forge(&plaque::rivet(half, end), finish::DARK);
        }
    }

    pub(super) fn emit(&self, output: &mut impl Write, name: &str) -> io::Result<()> {
        emit_rust(output, name, &self.0, RustReach::Crate)
    }
}
