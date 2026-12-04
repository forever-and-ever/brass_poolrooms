//! Lay the common Lockout Grille dies on the atelier's anvil.

pub use brass_foundry::stock::{Edge, FOOT, SHADE};

use brass_foundry::{Model, stock};

use super::{
    forge::{ForgeBatch, Liner},
    materials::{Material, finish},
};

pub struct Grille(stock::Grille);

impl Grille {
    pub fn cased(casing: Liner, relief: impl Fn(f32, f32) -> f32) -> Wrought {
        Wrought::from(stock::Grille::cased(*casing, relief))
    }

    pub fn over(edge: Edge, relief: impl Fn(f32, f32) -> f32) -> Self {
        Self(stock::Grille::over(edge, relief))
    }

    pub fn wrought(&self, seat: f32) -> Wrought {
        Wrought::from(self.0.wrought(seat))
    }

    pub fn riveted(&self, lip: f32) -> Wrought {
        Wrought::from(self.0.riveted(lip))
    }
}

pub struct Wrought {
    pub mesh: Model,
    pub welds: Model,
    pub fasteners: Model,
    pub stud: Material,
}

impl From<stock::Wrought> for Wrought {
    fn from(
        stock::Wrought {
            mesh,
            welds,
            fasteners,
            stud,
        }: stock::Wrought,
    ) -> Self {
        Self {
            mesh,
            welds,
            fasteners,
            stud: Material::Stock(stud),
        }
    }
}

impl Wrought {
    /// Throw the mesh's shadow on what it covers, at height `receiver`.
    pub fn shade(&self, batch: &mut ForgeBatch, receiver: f32) {
        batch.shadow(&self.mesh, receiver, SHADE);
    }

    /// Forge it over whatever the batch already holds.
    pub fn fit(&self, batch: &mut ForgeBatch) {
        batch.forge(&self.mesh, finish::MACHINED);
        batch.forge(&self.welds, finish::DARK);
        batch.forge(&self.fasteners, self.stud);
    }
}
