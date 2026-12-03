//! The moving half of a figure wheel: which figures are stamped round it,
//! and how far it has turned. The wheel is the selectors' carriage on a rail
//! bent into a circle, with a punch mark to drop into at every line and a
//! sprung stop past the last line at either end.

use crate::swatch_atelier::selectors::motion::{Carriage, Detent, Motion, Stop, Track};

/// Arc of the wheel's face from one line of figures to the next.
pub const PITCH: f32 = 13.0;
/// Daylight between a wheel resting on its last line and its stop.
const CLEAR: f32 = 0.75;
/// Punch marks reckoned either side of the line nearest the crown.
const MARKS: i32 = 4;
/// The most lines a wheel spins through to bring up a figure it was given
/// from outside.
const SPIN: f64 = 9.0;
/// Seconds a refused wheel is shoved against its stop.
const SHOVE: f32 = 0.07;
/// The share of a quantum beneath which two figures are one, and the decimal
/// places past a gamut's own that a stepped figure is trued to.
const SLACK: f64 = 1e-6;
const TRUE: i32 = 6;
/// The most decimal places past a gamut's own that a figure is stamped to.
const SPARE: usize = 3;

/// The figures a wheel carries: every whole quantum from wherever it stands,
/// between `low` and `high`, written to `places` decimal places.
#[derive(Clone, Copy)]
pub struct Gamut {
    pub low: f64,
    pub high: f64,
    pub quantum: f64,
    pub places: usize,
}

impl Gamut {
    /// A figure as it is stamped: to the gamut's places, or to as many more
    /// as a figure typed between two quanta needs, [`SPARE`] at most.
    pub fn written(&self, figure: f64) -> String {
        let told = |places: &usize| {
            let grain = 10_f64.powi(*places as i32);
            ((figure * grain).round() / grain - figure).abs() <= SLACK * self.quantum
        };
        let places = (self.places..self.places + SPARE)
            .find(told)
            .unwrap_or(self.places + SPARE);
        let stamped = format!("{figure:.places$}");
        match stamped.strip_prefix('-') {
            Some(bare) if bare.bytes().all(|byte| matches!(byte, b'0' | b'.')) => bare.to_owned(),
            Some(bare) => format!("−{bare}"),
            None => stamped,
        }
    }

    /// A typed figure, held to the gamut.
    pub fn read(&self, typed: &str) -> Option<f64> {
        typed
            .trim()
            .replace('−', "-")
            .parse::<f64>()
            .ok()
            .filter(|figure| figure.is_finite())
            .map(|figure| figure.clamp(self.low, self.high))
    }

    /// Lines stamped below and above the line that carries `datum`. The last
    /// either way is the end of the range, however short of a quantum it
    /// falls.
    fn room(&self, datum: f64) -> [i32; 2] {
        [datum - self.low, self.high - datum]
            .map(|span| (span / self.quantum - SLACK).ceil().max(0.0) as i32)
    }

    /// The figure stamped `lines` on from the line that carries `datum`, or
    /// none past either end.
    fn line(&self, datum: f64, lines: i32) -> Option<f64> {
        let [down, up] = self.room(datum);
        match lines {
            lines if lines < -down || lines > up => None,
            0 => Some(datum),
            lines if lines == up => Some(self.high),
            lines if lines == -down => Some(self.low),
            lines => {
                let grain = 10_f64.powi(self.places as i32 + TRUE);
                Some(((datum + f64::from(lines) * self.quantum) * grain).round() / grain)
            }
        }
    }
}

/// What of a wheel's face a window shows.
pub struct Sight {
    /// Every line near the crown: its arc below the crown, and its figure.
    pub lines: Vec<(f32, String)>,
    /// The arcs below the crown between which the face is stamped. Past
    /// them it is hatched.
    pub stamped: [f32; 2],
}

/// A figure wheel's whole moving state.
#[derive(Default)]
pub struct Reel {
    /// The figure on the line the carriage's place is reckoned from.
    datum: Option<f64>,
    carriage: Carriage,
    /// A refused wheel's shove against a stop: which way, and the seconds
    /// left of it.
    shove: Option<(f32, f32)>,
}

impl Reel {
    /// How far the face has turned from its datum line, upward.
    pub fn place(&self) -> f32 {
        self.carriage.place
    }

    /// The line `figure` stands on. A figure on no line was given from
    /// outside: the wheel is stamped afresh about it, and spins up to it from
    /// as far off as the figure moved, [`SPIN`] lines at most.
    fn heed(&mut self, gamut: &Gamut, figure: f64) -> (f64, i32) {
        let datum = *self.datum.get_or_insert(figure);
        let [down, up] = gamut.room(datum);
        let lines = (figure - datum) / gamut.quantum;
        let line = if figure >= gamut.high {
            up
        } else if figure <= gamut.low {
            -down
        } else {
            (lines.round() as i32).clamp(-down, up)
        };
        let stamped = gamut
            .line(datum, line)
            .is_some_and(|stamped| (stamped - figure).abs() <= SLACK * gamut.quantum);
        if stamped {
            return (datum, line);
        }
        let spin = lines.clamp(-SPIN, SPIN) as f32 * PITCH;
        self.datum = Some(figure);
        self.carriage.place -= spin;
        self.carriage.drive -= spin;
        (figure, 0)
    }

    /// Send the wheel `lines` on from `figure`, as far as its range allows,
    /// and return the lines refused. A refused wheel is shoved against its
    /// stop.
    pub fn step(&mut self, gamut: &Gamut, figure: &mut f64, lines: i32) -> i32 {
        let (datum, from) = self.heed(gamut, *figure);
        let [down, up] = gamut.room(datum);
        let to = from.saturating_add(lines).clamp(-down, up);
        if let Some(stamped) = gamut.line(datum, to) {
            *figure = stamped;
        }
        let refused = lines - (to - from);
        if refused != 0 {
            self.shove = Some((refused.signum() as f32, SHOVE));
        }
        refused
    }

    /// Advance by `dt` toward the line `figure` stands on. A `hand` hauls
    /// the face toward a place instead, and the figure follows whichever
    /// line then stands nearest the crown.
    pub fn turn(
        &mut self,
        dt: f32,
        wet: bool,
        gamut: &Gamut,
        figure: &mut f64,
        hand: Option<f32>,
    ) -> Motion {
        let (datum, mut goal) = self.heed(gamut, *figure);
        let [down, up] = gamut.room(datum);
        let near = ((self.carriage.place / PITCH).round() as i32).clamp(-down, up);
        if hand.is_some() {
            goal = near;
            if let Some(stamped) = gamut.line(datum, near) {
                *figure = stamped;
            }
        }
        let stations = (near.saturating_sub(MARKS).max(-down)..=near.saturating_add(MARKS).min(up))
            .map(|line| line as f32 * PITCH)
            .collect::<Vec<_>>();
        let stop = Stop::BUFFER;
        let reach = [-(down as f32) * PITCH - CLEAR, up as f32 * PITCH + CLEAR];
        let track = Track {
            stations: &stations,
            reach,
            detent: Detent::PUNCH,
            stop,
            wet,
        };
        let shoved = self.shove.take().map(|(way, left)| {
            if left > dt {
                self.shove = Some((way, left - dt));
            }
            reach[usize::from(way > 0.0)] + way * stop.stroke
        });
        let hand = hand
            .or(shoved)
            .map(|place| place.clamp(reach[0] - stop.stroke, reach[1] + stop.stroke));
        let motion = self.carriage.advance(dt, &track, goal as f32 * PITCH, hand);
        if !motion.live && goal != 0 {
            self.datum = gamut.line(datum, goal);
            self.carriage = Carriage::parked(0.0);
        }
        motion
    }

    /// What a window shows of the face `span` of arc either side of the
    /// crown.
    pub fn sight(&self, gamut: &Gamut, span: f32) -> Sight {
        let Some(datum) = self.datum else {
            return Sight {
                lines: Vec::new(),
                stamped: [-span, span],
            };
        };
        let place = self.carriage.place;
        let [down, up] = gamut.room(datum);
        let [first, last] = [-1.0, 1.0].map(|side| ((place + side * span) / PITCH).round() as i32);
        Sight {
            lines: (first.max(-down)..=last.min(up))
                .filter_map(|line| {
                    let figure = gamut.line(datum, line)?;
                    Some((line as f32 * PITCH - place, gamut.written(figure)))
                })
                .collect(),
            stamped: [
                (-(down as f32) - 0.5) * PITCH - place,
                (up as f32 + 0.5) * PITCH - place,
            ],
        }
    }
}
