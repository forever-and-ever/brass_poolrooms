//! What a runner is: the spin that specifies it, the anatomy every spin
//! shares, and the gauge its engravings impose on the hardware. Lengths are
//! design points; heights are above the engraved bed, which lies level with
//! the panel.

use std::f32::consts::PI;

use super::{super::motion::Detent, works::Bar};
use crate::swatch_atelier::forge::Liner;

/// Footprint of one frame bar. Adjacent stations share it, so the bars land
/// in the gutters between engravings.
pub const BAR: f32 = 5.0;
/// Width and height of each rail, and how much of that width the frame
/// rides. The rest stands clear outside the frame, for a grip to cross.
pub const RAIL: f32 = 7.0;
pub const RAIL_TOP: f32 = 3.0;
pub const TREAD: f32 = 4.5;
/// Width of the void beside each rail and beyond each stanchion: the room a
/// grip comes down through.
pub const VOID: f32 = 3.0;
/// A grip: the gauge of its sheet, how far in from each end of the frame's
/// long edge it starts, how far it flares on its way to the rail's edge, and
/// the radius it is bent to there.
pub const PLY: f32 = 0.6;
pub const GRIP_INSET: f32 = 3.0;
pub const GRIP_FLARE: f32 = 3.0;
pub const GRIP_BEND: f32 = 1.6;
/// The detent: half its width where it leaves the frame, and how far beyond
/// the rail its point stands.
pub const DETENT: [f32; 2] = [2.6, 2.0];
/// The punch mark that seats the detent at a station: its half-width where
/// it breaks the rail's edge, which is the half-width of the well it makes;
/// how far in across the rail's top it reaches; and its depth at the edge.
pub const MARK: [f32; 3] = [Detent::PUNCH.notch, 2.5, 1.6];
/// Length of the tongue on each end of the frame, the depth of the socket cut
/// for it in a stanchion, the socket's half-width at its root and at its mouth,
/// and the daylight between a resting end runner's tongue and its socket's
/// root.
pub const TONGUE: f32 = 1.4;
pub const SOCKET: f32 = 1.0;
pub const SOCKET_HALF: [f32; 2] = [2.4, 3.6];
pub const CLEAR: f32 = 0.4;
/// Length and height of a stanchion.
pub const POST: f32 = 6.0;
pub const POST_TOP: f32 = 5.4;
/// Frame underside and crown; crystal underside and table.
pub const SOLE: f32 = 3.2;
pub const CROWN: f32 = 9.2;
pub const SEAT: f32 = 4.6;
pub const TABLE: f32 = 8.3;
/// The crystal's rim, table outward: a shallow facet that mirrors the key
/// light to the eye, then a steep one that does the bending.
pub const RIM: [(f32, f32); 2] = [(2.5, PI * 0.1), (2.5, PI * 0.25)];
/// Extra gutter isolating the siding from the engraved stations.
pub const SIDING_GAP: f32 = 8.0;
/// Swept plan area that makes one canonical water impulse, and its ceiling;
/// the shipped rail's own law.
pub const AREA_PER_IMPULSE: f32 = 2_000.0;
pub const IMPULSE_CEILING: f32 = 1.6;

// A seated tongue reaches into its socket, and the frame stops short of the
// stanchion's face.
const _: () = assert!(TONGUE > SOCKET && CLEAR < SOCKET);

/// What the engraved bed is made of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bed {
    /// A black recess under light ink.
    Abyss,
    /// A bone scale under soot ink: the slide rule proper.
    Bone,
    /// A black stencil over a lamp the runner carries beneath it.
    Lamplit,
}

/// One engraved option: its line and an optional gloss beneath it.
#[derive(Clone, Copy)]
pub struct Engraving {
    pub line: &'static str,
    pub gloss: &'static str,
}

impl Engraving {
    pub const fn line(line: &'static str) -> Self {
        Self { line, gloss: "" }
    }

    pub const fn glossed(line: &'static str, gloss: &'static str) -> Self {
        Self { line, gloss }
    }
}

/// One spin on the runner.
#[derive(Clone, Copy)]
pub struct Spin {
    pub options: &'static [Engraving],
    /// The rail runs down-screen and the engravings stack.
    pub ladder: bool,
    /// Station zero is a hatched siding: the runner parked on no option.
    pub siding: bool,
    pub bed: Bed,
    pub scale: f32,
}

/// The dimensions one spin's engravings impose on its hardware.
pub struct Gauge {
    pub pitch: f32,
    /// Half-width of the bed across the rail.
    pub bed: f32,
    pub stations: Vec<f32>,
    /// Bed ends along the rail: the inner faces of the stanchions.
    pub ends: [f32; 2],
}

impl Gauge {
    /// Size the hardware around the largest engraving, `block` being its
    /// extent along and across the rail. Type is never squeezed to fit.
    pub fn strike(spin: &Spin, block: [f32; 2]) -> Self {
        let pad = if spin.ladder { [5.0, 10.0] } else { [9.0, 5.0] };
        let pitch = block[0] + 2.0 * pad[0] + BAR;
        let gutter = |index: usize| {
            if spin.siding && index > 0 {
                SIDING_GAP
            } else {
                0.0
            }
        };
        let last = spin.options.len().saturating_sub(1);
        let place = |index: usize| index as f32 * pitch + gutter(index);
        let centre = f32::midpoint(place(0), place(last));
        let stations = (0..=last)
            .map(|index| place(index) - centre)
            .collect::<Vec<_>>();
        // An end runner rests with its tongue a hair short of its socket's root.
        let overhang = 0.5 * pitch + 0.5 * BAR + TONGUE + CLEAR - SOCKET;
        Self {
            pitch,
            bed: block[1] * 0.5 + pad[1],
            ends: [
                place(0) - centre - overhang,
                place(last) - centre + overhang,
            ],
            stations,
        }
    }

    /// Half-extents of the runner's window and of its frame.
    pub fn window(&self) -> [f32; 2] {
        [0.5 * self.pitch - 0.5 * BAR, self.bed]
    }

    pub fn outline(&self) -> [f32; 2] {
        [0.5 * self.pitch + 0.5 * BAR, self.bed + 0.5 + TREAD]
    }

    /// Carriage places at which the frame first touches each stop.
    pub fn reach(&self) -> [f32; 2] {
        [
            self.stations.first().map_or(0.0, |first| first - CLEAR),
            self.stations.last().map_or(0.0, |last| last + CLEAR),
        ]
    }

    /// How far each rail's outer edge stands from the middle of the bed.
    pub fn flank(&self) -> f32 {
        self.bed + 0.5 + RAIL
    }

    /// The casing of the hole the rails and stanchions stand in, about the
    /// middle of the bed, with void all round them.
    pub fn casing(&self) -> Liner {
        Liner::around([
            (self.ends[1] - self.ends[0]) * 0.5 + POST + VOID,
            self.flank() + VOID,
        ])
    }

    pub fn rail(&self, side: f32) -> Bar {
        let near = side * (self.bed + 0.5);
        let far = side * self.flank();
        Bar {
            along: [self.ends[0] - POST, self.ends[1] + POST],
            across: [near.min(far), near.max(far)],
            rise: [0.0, RAIL_TOP],
            bevel: 0.8,
        }
    }
}
