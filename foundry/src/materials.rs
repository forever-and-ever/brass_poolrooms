//! Named finishes and inks of the parallel-camera foundry.

use crate::{Vec3, Vertex, darkened_lit, lit};

/// One of the stock finishes used under the parallel eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Finish {
    /// Bare bronze at the named finish's exposure.
    Bronze(f32),
    /// Work-darkened bronze at the named finish's exposure.
    Darkened(f32),
    /// The inside of an unlit opening.
    Abyss,
}

impl Finish {
    /// The finish's optical response seen straight down onto the assembly.
    pub fn shade(self, vertex: Vertex) -> [u8; 4] {
        let sight = Vertex::new(Vec3::ZERO, vertex.normal);
        match self {
            Self::Bronze(exposure) => lit(sight, exposure),
            Self::Darkened(exposure) => darkened_lit(sight, exposure),
            Self::Abyss => ink::ABYSS,
        }
    }
}

pub mod finish {
    //! Finishes of machine stock.

    use super::Finish;

    /// Cast and work-darkened faceplates.
    pub const CAST: Finish = Finish::Darkened(1.0);
    /// Darkened stock and fasteners standing against brighter metal.
    pub const DARK: Finish = Finish::Darkened(1.15);
    /// Darkened stock under a hand.
    pub const DARK_GRIPPED: Finish = Finish::Darkened(1.3);
    /// Bare machined bronze.
    pub const MACHINED: Finish = Finish::Bronze(1.0);
    /// Machined bronze under a hand.
    pub const GRIPPED: Finish = Finish::Bronze(1.14);
    /// Rolled sheet left bare.
    pub const STRAP: Finish = Finish::Bronze(0.86);
    /// Rolled sheet, blacked.
    pub const SHEET: Finish = Finish::Darkened(0.6);
    /// The inside of an unlit opening.
    pub const ABYSS: Finish = Finish::Abyss;
}

pub mod ink {
    //! Inks carried by machine stock.

    /// The inside of an unlit opening.
    pub const ABYSS: [u8; 4] = [3, 3, 4, 255];
    /// A legend stamped into bright metal.
    pub const STAMP: [u8; 4] = [24, 18, 12, 255];
    /// The lit lip of the stamping.
    pub const STAMP_LIP: [u8; 4] = [238, 212, 166, 130];
}
