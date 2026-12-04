//! One equation of motion for every selector.
//!
//! A drive station follows a bounded-acceleration course to the chosen
//! detent and hauls the carriage through a sprung hitch. The carriage
//! therefore owns real inertia: it lags the drive under way, overruns it on
//! arrival, and comes to rest inside the detent's well the way that kind of
//! detent lets it. Lengths are design points along the rail, time is seconds, and the
//! carriage has unit mass, so every force below is an acceleration. A dial
//! is the same rail bent round its spindle: its nose is the carriage, and its
//! arc is counted in the same points.

use std::f32::consts::{PI, TAU};

/// Acceleration and cruising pace of the drive.
const SURGE: f32 = 9_000.0;
/// Cruising pace of the drive.
pub const PACE: f32 = 1_100.0;
/// Water impulse of a stop struck at the hand's full pace, and the closing
/// pace beneath which a touch is silent.
pub const HAMMER: f32 = 0.5;
pub const HAMMER_PACE: f32 = 30.0;
/// Angular frequency of a hand hauling the carriage; critically damped.
const HAND: f32 = TAU * 14.0;
/// Viscous shear on the bearings, dry and submerged, and the form drag of
/// the frame's blunt section through water.
const SHEAR_DRY: f32 = 3.0;
const SHEAR_WET: f32 = 14.0;
const FORM_DRAG: f32 = 0.0015;
/// Coulomb rub of the frame on its ways, and the pace beneath which it can
/// hold the carriage.
const RUB: f32 = 30.0;
const CREEP: f32 = 2.0;
/// The carriage rocks on its ways because the drive hauls it below its
/// centre of mass: lean per unit acceleration, angular frequency, damping
/// ratio, and the play at which it binds.
const ROCK_LEAN: f32 = 2.6e-6;
const ROCK: f32 = TAU * 13.0;
const ROCK_LOSS: f32 = 0.22;
const ROCK_PLAY: f32 = 0.055;
/// Integration rate.
const RATE: f32 = 960.0;

/// How one kind of mechanism hauls its carriage to a station and holds it
/// there.
#[derive(Clone, Copy)]
pub struct Detent {
    /// Angular frequency and damping ratio of the sprung hitch.
    pub hitch: [f32; 2],
    /// Half-width of the well at each station.
    pub notch: f32,
    /// Angular frequency and damping ratio of a carriage seated at the
    /// well's floor.
    pub seat: [f32; 2],
    /// Width of the lip raised round the well, and its height as a share of
    /// the well's depth.
    pub lip: [f32; 2],
}

impl Detent {
    /// A sprung ball in a wide notch. It is soft, and nothing damps it but
    /// bearing rub and water, so the carriage rings down in it.
    pub const BALL: Self = Self {
        hitch: [TAU * 10.0, 0.10],
        notch: 6.0,
        seat: [TAU * 6.0, 0.0],
        lip: [0.0; 2],
    };
    /// A sprung tooth over a punch mark: a narrow crater with the metal the
    /// punch displaced raised in a lip round it. The tooth climbs the lip,
    /// drops in, and rubs to rest against the crater's flanks: it clicks.
    pub const PUNCH: Self = Self {
        hitch: [TAU * 16.0, 0.15],
        notch: 2.4,
        seat: [TAU * 18.0, 0.2],
        lip: [1.0, 0.15],
    };

    /// An undamped hitch overruns its parked drive by at most twice the lag
    /// it carried under acceleration. Held below the well's half-width, no
    /// arrival can lift the carriage out of the well it was sent to:
    /// momentum never chooses.
    const fn holds(self) -> bool {
        2.0 * SURGE / (self.hitch[0] * self.hitch[0]) < self.notch
    }
}

const _: () = assert!(Detent::BALL.holds() && Detent::PUNCH.holds());

/// How one kind of stop resists the carriage./// How one kind of stop resists the carriage.
#[derive(Clone, Copy)]
pub struct Stop {
    /// Linear rate of the return spring.
    pub rate: f32,
    /// Viscous resistance to closing.
    pub loss: f32,
    /// Plunger travel before the stop goes solid.
    pub stroke: f32,
    /// Fraction of its depression a released plunger recovers per second.
    pub recovery: f32,
}

impl Stop {
    /// A coil-sprung plunger: lively, nearly lossless.
    pub const BUFFER: Self = Self {
        rate: 10_100.0,
        loss: 44.0,
        stroke: 5.0,
        recovery: 90.0,
    };
    /// Metal seating in metal: it gives a hair, and is solid.
    pub const SOCKET: Self = Self {
        rate: 10_100.0,
        loss: 120.0,
        stroke: 0.3,
        recovery: 90.0,
    };
}

/// The fixed half of the model.
#[derive(Clone, Copy)]
pub struct Track<'a> {
    /// Detent stations along the rail, ascending.
    pub stations: &'a [f32],
    /// Carriage places at which it first touches the low and the high stop.
    pub reach: [f32; 2],
    pub detent: Detent,
    pub stop: Stop,
    pub wet: bool,
}

impl Track<'_> {
    /// Index of the station nearest `place`.
    pub fn nearest(&self, place: f32) -> usize {
        self.stations
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| (*a - place).abs().total_cmp(&(*b - place).abs()))
            .map_or(0, |(index, _)| index)
    }

    /// Offset of `place` from its nearest station.
    fn stray(&self, place: f32) -> f32 {
        self.stations
            .get(self.nearest(place))
            .map_or(0.0, |station| place - station)
    }

    /// What the detent does to a carriage at `place` moving at `pace`. Inside
    /// a well its cosine flanks centre the carriage and rub it; on a lip the
    /// carriage is turned down whichever slope it stands on.
    fn hold(&self, place: f32, pace: f32) -> f32 {
        let Detent {
            notch,
            seat: [rate, loss],
            lip: [brim, height],
            ..
        } = self.detent;
        let stray = self.stray(place);
        let out = stray.abs() - notch;
        let flank = rate * rate * (notch / PI);
        if out < 0.0 {
            -flank * (PI * stray / notch).sin() - 2.0 * loss * rate * pace
        } else if out < brim {
            let crest = height * 2.0 * flank * (notch / PI);
            -stray.signum() * crest * (PI / brim) * (TAU * out / brim).sin()
        } else {
            0.0
        }
    }
}

/// What one frame of motion did, for the water and the repaint clock.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    /// Signed travel of the carriage.
    pub travel: f32,
    /// Closing pace at which each stop was first met.
    pub struck: [f32; 2],
    /// Whether anything is still moving.
    pub live: bool,
}

/// The moving half of the model.
#[derive(Clone, Copy, Default)]
pub struct Carriage {
    /// Carriage place along the rail.
    pub place: f32,
    pace: f32,
    /// Station of the drive end of the hitch.
    pub drive: f32,
    drive_pace: f32,
    /// Rock about the cross-rail axis; positive lifts the high-station end.
    pub rock: f32,
    rock_rate: f32,
    /// Depression of the low and the high stop's plunger.
    pub stops: [f32; 2],
}

impl Carriage {
    /// A carriage at rest on `place`.
    pub fn parked(place: f32) -> Self {
        Self {
            place,
            drive: place,
            ..Self::default()
        }
    }

    /// Advance by `dt` toward the station `goal`. A `hand` hauls the carriage
    /// toward its own place instead and declutches the drive, which then
    /// freewheels with the carriage.
    pub fn advance(&mut self, dt: f32, track: &Track<'_>, goal: f32, hand: Option<f32>) -> Motion {
        let steps = (dt * RATE).ceil().clamp(1.0, 64.0);
        let h = dt / steps;
        let start = self.place;
        let shear = if track.wet { SHEAR_WET } else { SHEAR_DRY };
        let [hitch, hitch_loss] = track.detent.hitch;
        let mut motion = Motion::default();
        for _ in 0..steps as u32 {
            let mut force = track.hold(self.place, self.pace) - shear * self.pace;
            if track.wet {
                force -= FORM_DRAG * self.pace * self.pace.abs();
            }
            if let Some(hand) = hand {
                self.drive = self.place;
                self.drive_pace = self.pace.clamp(-PACE, PACE);
                force += HAND * HAND * (hand - self.place) - 2.0 * HAND * self.pace;
            } else {
                let gap = goal - self.drive;
                let course = gap.signum() * PACE.min((2.0 * SURGE * gap.abs()).sqrt());
                self.drive_pace += (course - self.drive_pace).clamp(-SURGE * h, SURGE * h);
                if gap.abs() <= (self.drive_pace * h).abs() {
                    self.drive = goal;
                    self.drive_pace = 0.0;
                } else {
                    self.drive += self.drive_pace * h;
                }
                force += hitch * hitch * (self.drive - self.place)
                    + 2.0 * hitch_loss * hitch * (self.drive_pace - self.pace);
            }
            for (side, outward) in [(0, -1.0), (1, 1.0)] {
                let depth = outward * (self.place - track.reach[side]);
                let closing = outward * self.pace;
                let free = self.stops[side] * (1.0 - track.stop.recovery * h).max(0.0);
                if depth > 0.0 && depth >= free {
                    if self.stops[side] == 0.0 {
                        motion.struck[side] = motion.struck[side].max(closing);
                    }
                    self.stops[side] = depth;
                    let push = track.stop.rate * depth + track.stop.loss * closing;
                    force -= outward * push.max(0.0);
                } else {
                    self.stops[side] = free;
                }
            }
            if self.pace.abs() < CREEP && force.abs() < RUB {
                self.pace = 0.0;
                force = 0.0;
            } else {
                let slip = if self.pace.abs() < CREEP {
                    force
                } else {
                    self.pace
                };
                force -= RUB * slip.signum();
                self.pace += force * h;
            }
            self.place += self.pace * h;
            for (side, outward) in [(0, -1.0), (1, 1.0)] {
                let solid = track.reach[side] + outward * track.stop.stroke;
                if outward * (self.place - solid) > 0.0 {
                    self.place = solid;
                    self.pace = 0.0;
                }
            }
            self.rock_rate += (ROCK * ROCK * (ROCK_LEAN * force - self.rock)
                - 2.0 * ROCK_LOSS * ROCK * self.rock_rate)
                * h;
            self.rock += self.rock_rate * h;
            if self.rock.abs() > ROCK_PLAY {
                self.rock = ROCK_PLAY.copysign(self.rock);
                self.rock_rate = 0.0;
            }
        }
        motion.travel = self.place - start;
        let settled = hand.is_none()
            && self.drive == goal
            && (self.place - goal).abs() < 0.02
            && self.pace == 0.0
            && self.rock.abs() < 2e-4
            && self.rock_rate.abs() < 2e-2
            && self.stops.iter().all(|depth| *depth < 0.02);
        if settled {
            *self = Self::parked(goal);
        }
        motion.live = !settled;
        motion
    }
}
