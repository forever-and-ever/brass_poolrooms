//! What a runner is: the spin that specifies it, the anatomy every spin
//! shares, and the gauge its engravings impose on the hardware. Lengths are
//! design points; heights are above the engraved bed.

use std::f32::consts::PI;

use brass_poolrooms::egui::Color32;

use super::{super::motion::Stop, works::Bar};

/// Footprint of one frame bar. Adjacent stations share it, so the bars land
/// in the gutters between engravings.
pub const BAR: f32 = 5.0;
/// Width and height of each way.
pub const WAY: f32 = 4.0;
pub const WAY_TOP: f32 = 3.0;
/// Room beyond the fore way for the detent plunger, and the comb it rides.
pub const DETENT_ZONE: f32 = 7.0;
pub const COMB: f32 = 2.6;
pub const BALL: f32 = 1.9;
/// Height of the drive trench's floor.
pub const PIT: f32 = -3.2;
/// Width of the cover's open slot, through which the hitch reaches the drive.
pub const SLOT: f32 = 2.8;
/// Underside and margin of the bedplate.
pub const SOLE_PLATE: f32 = -3.6;
pub const MARGIN: f32 = 3.5;
/// Daylight between a resting end runner and its stop, the stop's projection
/// from its stanchion, and the stanchion's length.
pub const CLEAR: f32 = 0.75;
pub const REACH: f32 = 10.0;
pub const POST: f32 = 6.0;
/// Axis height of every stop.
pub const STOP_AXIS: f32 = 6.0;
/// Frame underside and crown; crystal underside and table.
pub const SOLE: f32 = 4.2;
pub const CROWN: f32 = 9.2;
pub const SEAT: f32 = 4.6;
pub const TABLE: f32 = 8.3;
/// The crystal's rim, table outward: a shallow facet that mirrors the key
/// light to the eye, then a steep one that does the bending.
pub const RIM: [(f32, f32); 2] = [(2.5, PI * 0.1), (2.5, PI * 0.25)];
/// Extra gutter isolating the siding from the engraved stations.
pub const SIDING_GAP: f32 = 8.0;
/// Pitch and height of a rack's teeth, which stand up from its way toward
/// the eye, and the tooth count, pitch radius and face width of the pinions
/// that ride them on edge.
pub const RACK_PITCH: f32 = 2.0;
pub const TOOTH: f32 = 0.8;
pub const PINION_TEETH: usize = 7;
pub const PINION: f32 = PINION_TEETH as f32 * RACK_PITCH / (2.0 * PI);
pub const PINION_FACE: f32 = 2.4;
/// Radius of the cord sheaves, and of the cord.
pub const SHEAVE: f32 = 5.4;
pub const CORD: f32 = 0.6;
/// Swept plan area that makes one canonical water impulse, and its ceiling;
/// the shipped rail's own law.
pub const AREA_PER_IMPULSE: f32 = 2_000.0;
pub const IMPULSE_CEILING: f32 = 1.6;

pub const SOOT: Color32 = Color32::from_rgb(24, 22, 20);
pub const ABYSS: Color32 = Color32::from_rgb(3, 3, 4);
pub const LAMP: Color32 = Color32::from_rgb(255, 186, 104);

/// What the engraved bed is made of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bed {
    /// A black recess under light ink.
    Abyss,
    /// A bone scale under soot ink: the slide rule proper.
    Bone,
    /// A black stencil over a lamp the carriage hauls beneath it.
    Lamplit,
}

/// What hauls the carriage.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Drive {
    /// Four pinions at the frame's corners, riding racks cut in the tops of
    /// the ways.
    Rack,
    /// A tuning cord looped over a capstan and an idler.
    Cord,
}

impl Drive {
    /// Width of the trench this drive runs in, if it needs one.
    pub const fn trench(self) -> Option<f32> {
        match self {
            Self::Rack => None,
            Self::Cord => Some(16.0),
        }
    }
}

/// What arrests the carriage at each end of the rail.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Arrest {
    Sprung,
    Rubber,
    Dashpot,
}

impl Arrest {
    pub const fn law(self) -> Stop {
        match self {
            Self::Sprung => Stop::BUFFER,
            Self::Rubber => Stop::BUMPER,
            Self::Dashpot => Stop::DASHPOT,
        }
    }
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
    pub drive: Drive,
    pub arrest: Arrest,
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
    drive: Drive,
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
        let overhang = 0.5 * pitch + 0.5 * BAR + CLEAR + REACH;
        Self {
            pitch,
            bed: block[1] * 0.5 + pad[1],
            drive: spin.drive,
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
        [0.5 * self.pitch + 0.5 * BAR, self.bed + WAY + 1.0]
    }

    /// Carriage places at which the frame first touches each stop.
    pub fn reach(&self) -> [f32; 2] {
        [
            self.stations.first().map_or(0.0, |first| first - CLEAR),
            self.stations.last().map_or(0.0, |last| last + CLEAR),
        ]
    }

    /// The comb's outer edge, fore of everything.
    pub fn fore(&self) -> f32 {
        -(self.bed + WAY + 0.5 + DETENT_ZONE)
    }

    /// The drive trench's near and far walls, aft of the ways.
    pub fn trench(&self) -> Option<[f32; 2]> {
        let near = self.bed + WAY + 2.5;
        self.drive.trench().map(|width| [near, near + width])
    }

    /// Where a pinion's axle stands from the frame's centre: clear of the end
    /// bar along the rail, over the middle of its rack across it, and as
    /// high above the bed as mesh with the rack holds it.
    pub fn axle(&self) -> [f32; 3] {
        [
            self.outline()[0] + 0.3 + PINION + TOOTH * 0.5,
            self.bed + 0.5 + WAY * 0.5,
            WAY_TOP - TOOTH * 0.5 + PINION,
        ]
    }

    pub fn trench_along(&self) -> [f32; 2] {
        [self.ends[0] - POST + 1.0, self.ends[1] + POST - 1.0]
    }

    pub fn plate_along(&self) -> [f32; 2] {
        [self.ends[0] - POST - MARGIN, self.ends[1] + POST + MARGIN]
    }

    pub fn plate_across(&self) -> [f32; 2] {
        let aft = self.trench().map_or(self.outline()[1], |[_, far]| far);
        [self.fore() - MARGIN, aft + MARGIN]
    }

    pub fn way(&self, side: f32) -> Bar {
        let near = side * (self.bed + 0.5);
        let far = side * (self.bed + 0.5 + WAY);
        Bar {
            along: [self.ends[0] - POST, self.ends[1] + POST],
            across: [near.min(far), near.max(far)],
            rise: [
                0.0,
                match self.drive {
                    Drive::Rack => WAY_TOP - TOOTH,
                    Drive::Cord => WAY_TOP,
                },
            ],
            bevel: 0.8,
        }
    }
}
