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
const SPIN: f32 = 9.0;
/// Seconds a refused wheel is shoved against its stop.
const SHOVE: f32 = 0.07;
/// The share of a quantum beneath which two figures are one, and the decimal
/// places past a gamut's own that a line's figure is trued to.
const SLACK: f64 = 1e-6;
const TRUE: i32 = 6;
/// The most decimal places past a gamut's own that a figure is penned to.
const SPARE: usize = 3;

/// The figures a wheel carries, one to a line: every whole quantum up from
/// `low`, and `high` on the last, however short of a quantum it falls. Each
/// is written to `places` decimal places.
#[derive(Clone, Copy)]
pub struct Gamut {
    pub low: f64,
    pub high: f64,
    pub quantum: f64,
    pub places: usize,
}

/// A figure's sign as it is written.
fn signed(figure: String) -> String {
    match figure.strip_prefix('-') {
        Some(bare) if bare.bytes().all(|byte| matches!(byte, b'0' | b'.')) => bare.to_owned(),
        Some(bare) => format!("−{bare}"),
        None => figure,
    }
}

impl Gamut {
    /// The last line. The first is line 0.
    fn top(&self) -> i32 {
        ((self.high - self.low) / self.quantum - SLACK)
            .ceil()
            .max(0.0) as i32
    }

    /// The figure stamped on `line`, or none past either end.
    fn stamped(&self, line: i32) -> Option<f64> {
        let top = self.top();
        match line {
            line if line < 0 || line > top => None,
            0 => Some(self.low),
            line if line == top => Some(self.high),
            line => {
                let grain = 10_f64.powi(self.places as i32 + TRUE);
                Some(((self.low + f64::from(line) * self.quantum) * grain).round() / grain)
            }
        }
    }

    /// The line whose figure stands nearest `figure`.
    fn line(&self, figure: f64) -> i32 {
        let top = self.top();
        let below = (((figure - self.low) / self.quantum).floor() as i32).clamp(0, top);
        let above = (below + 1).min(top);
        let short = |line| {
            self.stamped(line)
                .map_or(f64::INFINITY, |stamped| (stamped - figure).abs())
        };
        if short(above) <= short(below) {
            above
        } else {
            below
        }
    }

    /// A figure as it is stamped.
    pub fn written(&self, figure: f64) -> String {
        signed(format!("{figure:.places$}", places = self.places))
    }

    /// A figure that stands between two lines, as it is penned: in full, or
    /// cut off [`SPARE`] places past the gamut's own. None of a figure the
    /// wheel carries.
    pub fn penned(&self, figure: f64) -> Option<String> {
        let near = self.stamped(self.line(figure))?;
        if (near - figure).abs() <= SLACK * self.quantum {
            return None;
        }
        let full = figure.to_string();
        let cut = full
            .find('.')
            .map(|point| point + 1 + self.places + SPARE)
            .filter(|cut| *cut < full.len());
        Some(signed(match cut {
            Some(cut) => format!("{}…", &full[..cut]),
            None => full,
        }))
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
    /// The line the carriage's place is reckoned from.
    datum: Option<i32>,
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

    /// The datum line, and how many lines on from it stands the line nearest
    /// `figure`. A figure further than [`SPIN`] lines from where the face
    /// stands was given from outside: the face is taken up that far short
    /// of it, and spins the rest.
    fn heed(&mut self, gamut: &Gamut, figure: f64) -> (i32, i32) {
        let line = gamut.line(figure);
        let datum = *self.datum.get_or_insert(line);
        let reach = SPIN * PITCH;
        let ahead = (line - datum) as f32 * PITCH - self.carriage.place;
        if ahead.abs() <= reach {
            return (datum, line - datum);
        }
        let taken = -ahead.clamp(-reach, reach) - self.carriage.place;
        self.datum = Some(line);
        self.carriage.place += taken;
        self.carriage.drive += taken;
        (line, 0)
    }

    /// Send the wheel `lines` on from the line nearest `figure`, as far as
    /// its range allows, and return the lines refused. A refused wheel is
    /// shoved against its stop. A wheel that is not turned leaves `figure`
    /// as it was given, between two lines or on one.
    pub fn step(&mut self, gamut: &Gamut, figure: &mut f64, lines: i32) -> i32 {
        let from = gamut.line(*figure);
        let to = from.saturating_add(lines).clamp(0, gamut.top());
        if let Some(stamped) = gamut.stamped(to).filter(|_| to != from) {
            *figure = stamped;
        }
        let refused = lines - (to - from);
        if refused != 0 {
            self.shove = Some((refused.signum() as f32, SHOVE));
        }
        refused
    }

    /// Advance by `dt` toward the line nearest `figure`. A `hand` hauls the
    /// face toward a place instead, and the figure follows whichever line
    /// then stands nearest the crown.
    pub fn turn(
        &mut self,
        dt: f32,
        wet: bool,
        gamut: &Gamut,
        figure: &mut f64,
        hand: Option<f32>,
    ) -> Motion {
        let (datum, mut goal) = self.heed(gamut, *figure);
        let [first, last] = [-datum, gamut.top() - datum];
        let near = ((self.carriage.place / PITCH).round() as i32).clamp(first, last);
        if hand.is_some() {
            if let Some(stamped) = gamut.stamped(datum + near).filter(|_| near != goal) {
                *figure = stamped;
            }
            goal = near;
        }
        let stations = (near.saturating_sub(MARKS).max(first)
            ..=near.saturating_add(MARKS).min(last))
            .map(|line| line as f32 * PITCH)
            .collect::<Vec<_>>();
        let stop = Stop::BUFFER;
        let reach = [first as f32 * PITCH - CLEAR, last as f32 * PITCH + CLEAR];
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
            self.datum = Some(datum + goal);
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
        let [first, last] = [-datum, gamut.top() - datum];
        let [from, to] = [-1.0, 1.0].map(|side| ((place + side * span) / PITCH).round() as i32);
        Sight {
            lines: (from.max(first)..=to.min(last))
                .filter_map(|line| {
                    let figure = gamut.stamped(datum + line)?;
                    Some((line as f32 * PITCH - place, gamut.written(figure)))
                })
                .collect(),
            stamped: [
                (first as f32 - 0.5) * PITCH - place,
                (last as f32 + 0.5) * PITCH - place,
            ],
        }
    }
}
