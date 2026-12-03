//! Figure wheels: a number set by turning a wheel that carries it.
//!
//! How one is made and installed:
//!
//! 1. A rectangular hole is cut in the panel and cased with a Liner.
//! 2. A faceplate is let into the casing, level with the panel. A window is
//!    cut through it, and beside the window whatever apertures the hand's
//!    part needs; the same sheet is driven into each.
//! 3. A bronze wheel is turned from bar and a figure is stamped across its
//!    face at every quantum of its range. Past the last figure either way
//!    the face is flooded with soot enamel and hatched in caution enamel.
//! 4. The wheel is hung on an axle across the frame behind the faceplate,
//!    its crown just beneath the window. A rivet in each corner holds the
//!    faceplate to that frame, as it holds the toggle's: flat-headed,
//!    darkened, and set hard enough to draw the plate down into a dish
//!    round its head.
//! 5. A crystal is bedded in the window's lining over the wheel. The bevel
//!    ground round it is all that shows of it: the one that faces the key
//!    light returns it.
//! 6. A sprung tooth behind the plate drops into a punch mark at every
//!    line, and a sprung stop meets the wheel a hair past its last line
//!    either way.
//!
//! From the front that leaves the lip of the casing and of each lining; a
//! faceplate bare but for a dished rivet in each corner; and through the
//! window the
//! crown of a wheel, lit where it stands nearest and dark where it falls
//! away, the figure at its crown square to the eye and its neighbours
//! foreshortened above and below. Nothing lights and nothing points: the
//! figure nearest the eye is the number. At the end of its range the wheel
//! shows its hatching beside the last figure, and a hand that asks for more
//! turns it a little way into the hatching, against the stop, which throws
//! it back.
//!
//! What the hand takes to turn it is the open question; `hands` holds the
//! candidates.

mod hands;
mod reel;
mod wheel;

use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{
        self, Align, Event, Key, MouseWheelUnit, Rect, Sense,
        text::{CCursor, CCursorRange},
        vec2,
    },
    water::{Surface, Wetness},
};

use self::{
    hands::{Deed, Hand, Stand},
    reel::{Gamut, PITCH, Reel},
    wheel::{Punch, RADIUS},
};
use super::{
    forge::{ForgeBatch, Liner, beveled_slab, cylinder_z, dish, frame_dt, refusal_ping},
    lockout::{self, Edge, Grille},
    materials::{finish, ink},
};

/// Half the height of a faceplate, which is the toggle's, and of the window
/// cut through one.
const TALL: f32 = 15.5;
const WINDOW: f32 = 12.5;
/// The room a window leaves either side of its longest figure.
const ROOM: f32 = 4.0;
/// Width of the land the rivets stand in at either end of a faceplate, and
/// of the web left between two apertures.
const LAND: f32 = 4.8;
const WEB: f32 = 2.4;
/// The rivets in the corners of a faceplate, which are the toggle's: how
/// far in from each edge one stands, the radius and the depth of the dish it
/// draws the plate down into, and the radius and the height of its flat
/// head.
const INSET: f32 = 2.3;
const DISH: [f32; 2] = [2.0, 0.5];
const HEAD: [f32; 2] = [1.1, 0.7];
/// Break of a faceplate's edge.
const BREAK: f32 = 0.4;
/// The room kept round the casing, in which the feet of a Lockout Grille
/// stand.
const MARGIN: f32 = lockout::MOUNT + 0.5;
/// Trackpad travel, in points, that turns the wheel one line.
const NOTCH: f32 = 50.0;
/// Lines a page key takes the wheel on.
const LEAP: i32 = 10;

/// A figure wheel and the part the hand takes to turn it.
pub struct FigureWheel {
    reel: Reel,
    hand: Hand,
    /// A figure being typed onto the wheel.
    typed: Option<String>,
    /// Scroll travel short of a line.
    bank: f32,
}

/// A faceplate: its half-size, and the lining of the window cut through it.
#[derive(Clone, Copy)]
struct Faceplate {
    half: [f32; 2],
    lining: Liner,
}

impl Faceplate {
    /// Let it into its casing, level with the surface, and rivet its
    /// corners.
    fn fit(self, batch: &mut ForgeBatch) {
        let [wide, tall] = self.half;
        batch.forge(
            &beveled_slab(0.0, 0.0, wide, tall, -1.0, 0.0, BREAK),
            finish::CAST,
        );
        for [across, down] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            let [x, y] = [across * (wide - INSET), down * (tall - INSET)];
            batch.forge(&dish(x, y, [DISH[0], HEAD[0]], DISH[1]), finish::CAST);
            batch.forge(
                &cylinder_z(
                    x,
                    y,
                    -DISH[1],
                    HEAD[1] - DISH[1],
                    HEAD[0],
                    HEAD[0] - 0.25,
                    12,
                ),
                finish::DARK,
            );
        }
    }
}

/// Where the parts of one mechanism stand, in design points about the
/// middle of its casing.
struct Berth {
    casing: Liner,
    /// None where the crystal fills the casing.
    plate: Option<Faceplate>,
    /// Where the middle of the window stands, and the half-size it is clear.
    window: (f32, [f32; 2]),
    /// Where the middle of the hand's column stands.
    column: f32,
}

impl Berth {
    /// Room for a window that clears `wide` either side of its middle, and
    /// beside it a column of faceplate, `column` in half-width, for the
    /// hand's part.
    fn new(wide: f32, column: Option<f32>) -> Self {
        let Some(column) = column else {
            let casing = Liner::berthing([wide, TALL]);
            return Self {
                casing,
                plate: None,
                window: (0.0, casing.berth()),
                column: 0.0,
            };
        };
        let lining = Liner::driven([wide, WINDOW]);
        let reach = lining.hole()[0];
        let half = LAND + reach + 0.5 * WEB + column;
        let window = LAND + reach - half;
        Self {
            casing: Liner::berthing([half, TALL]),
            plate: Some(Faceplate {
                half: [half, TALL],
                lining,
            }),
            window: (window, [wide, WINDOW]),
            column: window + reach + WEB + column,
        }
    }
}

impl FigureWheel {
    fn new(hand: Hand) -> Self {
        Self {
            reel: Reel::default(),
            hand,
            typed: None,
            bank: 0.0,
        }
    }

    /// Lay out, drive, and paint one figure wheel over `gamut` at `scale`.
    /// `figure` changes the instant the hand decides, never when the wheel
    /// arrives.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        water: &mut Surface,
        id: impl egui::AsIdSalt,
        gamut: &Gamut,
        scale: f32,
        figure: &mut f64,
        locked: bool,
    ) {
        let punch = Punch::cut(ui, scale);
        let wide = [gamut.low, gamut.high]
            .map(|end| punch.width(ui.painter(), gamut.written(end)))
            .into_iter()
            .fold(0.0, f32::max)
            * 0.5
            + ROOM;
        let berth = Berth::new(wide, self.hand.column());
        let hole = berth.casing.hole();
        // The mechanism allocates its whole painted envelope: the cased
        // hole, and round it the room a Lockout Grille's feet stand in.
        let (envelope, _) = ui.allocate_exact_size(
            vec2(hole[0] + MARGIN, hole[1] + MARGIN) * 2.0 * scale,
            Sense::hover(),
        );
        let stand = Stand {
            origin: envelope.center(),
            scale,
        };
        let (window, column) = (
            stand.moved([berth.window.0, 0.0]),
            stand.moved([berth.column, 0.0]),
        );
        let glass = window.rect(berth.window.1);
        let id = ui.make_persistent_id(id);
        let pane = ui.interact(glass, id, Sense::click_and_drag());
        let dt = frame_dt(ui.ctx());

        let deed = if locked {
            self.typed = None;
            self.hand.rest(ui, dt);
            let barred = ui.interact(stand.rect(hole), id.with("barred"), Sense::click_and_drag());
            if barred.clicked() || barred.drag_started() {
                refusal_ping(water, barred.rect);
            }
            Deed::default()
        } else {
            let mut deed = self
                .hand
                .work(ui, water, id, column, &pane, self.reel.place(), dt);
            if self.typed.is_none() {
                if pane.double_clicked() {
                    self.typed = Some(gamut.written(*figure));
                } else if pane.clicked() {
                    pane.request_focus();
                }
                let mut sent = 0;
                if ui.rect_contains_pointer(stand.rect(hole)) {
                    sent += self.scrolled(ui);
                }
                if pane.has_focus() {
                    sent += keyed(ui, &pane);
                }
                if sent != 0 {
                    self.hand.nod(sent);
                    deed.lines += sent;
                }
            }
            chrome::shallow_tension(ui, &pane);
            deed
        };
        if self.reel.step(gamut, figure, deed.lines) != 0 {
            refusal_ping(water, glass);
        }
        // Only the rim stands in the water: the wheel turns behind its
        // crystal.
        let wet = water.wetness() != Wetness::Dry;
        let motion = self.reel.turn(
            dt,
            wet && matches!(self.hand, Hand::Rim { .. }),
            gamut,
            figure,
            deed.haul,
        );
        if motion.live {
            ui.ctx().request_repaint();
        }
        self.hand.wake(water, column, motion);

        if ui.is_rect_visible(envelope) {
            self.paint(ui, &berth, stand, gamut, &punch, wet, deed.held, locked);
        }
        self.type_figure(ui, id.with("typed"), glass, scale, &punch, gamut, figure);
    }

    /// This frame's scroll over the mechanism as whole lines, upward on.
    /// The scroll is taken, so that nothing the mechanism stands in scrolls
    /// with it. Some backends send one notch of a wheel as two line events,
    /// so a frame's line events are one notch; a trackpad's points are
    /// metered, and their remainder banked.
    fn scrolled(&mut self, ui: &egui::Ui) -> i32 {
        let [notch, points] = ui.input_mut(|input| {
            let mut turned = [0.0; 2];
            input.events.retain(|event| match event {
                Event::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                    ..
                } if delta.y != 0.0 && !(modifiers.ctrl || modifiers.command || modifiers.alt) => {
                    turned[usize::from(*unit == MouseWheelUnit::Point)] += delta.y;
                    false
                }
                _ => true,
            });
            input.smooth_scroll_delta.y = 0.0;
            turned
        });
        self.bank += points / NOTCH;
        let lines = self.bank.trunc();
        self.bank -= lines;
        lines as i32
            + if notch == 0.0 {
                0
            } else {
                notch.signum() as i32
            }
    }

    /// Take a figure typed onto the wheel at its crown, which opens with the
    /// standing figure selected. Enter or a click elsewhere strikes it, held
    /// to the gamut; Escape leaves the wheel as it stood.
    fn type_figure(
        &mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        glass: Rect,
        scale: f32,
        punch: &Punch,
        gamut: &Gamut,
        figure: &mut f64,
    ) {
        let Some(mut typed) = self.typed.take() else {
            return;
        };
        let line = Rect::from_center_size(glass.center(), vec2(glass.width(), PITCH * scale));
        // A child of its own, so that typing moves nothing laid out after
        // the wheel.
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(line));
        let visuals = child.visuals_mut();
        visuals.selection.bg_fill = ink::STAMP_LIP;
        visuals.selection.stroke.color = ink::STAMP;
        visuals.text_cursor.stroke.color = ink::STAMP;
        let response = child.put(
            line,
            egui::TextEdit::singleline(&mut typed)
                .id(id)
                .font(punch.font())
                .text_color(ink::STAMP)
                .background_color(egui::Color32::TRANSPARENT)
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::ZERO)
                .horizontal_align(Align::Center)
                .vertical_align(Align::Center)
                .desired_width(line.width())
                .min_size(line.size())
                .clip_text(true),
        );
        if ui.input(|input| input.key_pressed(Key::Escape)) {
            ui.memory_mut(|memory| memory.surrender_focus(id));
        } else if response.lost_focus() {
            if let Some(read) = gamut.read(&typed) {
                *figure = read;
            }
        } else {
            // The click that opened it was a click elsewhere, which would
            // take the focus straight back: ask once that click is over.
            if !response.has_focus() && !ui.input(|input| input.pointer.any_click()) {
                response.request_focus();
                let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
                state.cursor.set_char_range(Some(CCursorRange::two(
                    CCursor::new(0),
                    CCursor::new(typed.chars().count()),
                )));
                state.store(ui.ctx(), id);
            }
            self.typed = Some(typed);
        }
    }

    fn paint(
        &self,
        ui: &egui::Ui,
        berth: &Berth,
        stand: Stand,
        gamut: &Gamut,
        punch: &Punch,
        wet: bool,
        held: bool,
        locked: bool,
    ) {
        let painter = ui.painter();
        let (window, column) = (
            stand.moved([berth.window.0, 0.0]),
            stand.moved([berth.column, 0.0]),
        );
        let glass = berth.window.1;
        let mut batch = stand.batch();
        berth.casing.fit(&mut batch);
        if let Some(plate) = berth.plate {
            plate.fit(&mut batch);
        }
        batch.paint(painter);
        if let Some(plate) = berth.plate {
            let mut batch = window.batch();
            plate.lining.fit(&mut batch);
            batch.paint(painter);
        }
        for (berth, clear) in self.hand.apertures() {
            let mut batch = column.moved([0.0, berth]).batch();
            Liner::driven(clear).fit(&mut batch);
            batch.paint(painter);
        }

        let sight = self.reel.sight(gamut, wheel::span(glass[1]) + PITCH);
        let mut batch = window.batch();
        wheel::forge(&mut batch, glass, &sight);
        batch.paint(painter);
        let faced = painter.with_clip_rect(window.rect(glass).intersect(painter.clip_rect()));
        for (arc, figure) in &sight.lines {
            if self.typed.is_none() || arc.abs() > 0.5 * PITCH {
                punch.strike(&faced, window.origin, *arc, figure);
            }
        }

        let grille = locked.then(|| {
            Grille::over(Edge::about(berth.casing.hole()), |x, y| {
                self.hand.relief(x - berth.column, y)
            })
            .wrought(0.0)
        });
        let mut batch = window.batch();
        wheel::glaze(&mut batch, glass, wet);
        batch.paint(painter);
        let mut batch = stand.batch();
        if let Some(grille) = &grille {
            grille.shade(&mut batch, 0.0);
        }
        batch.paint(painter);
        let mut batch = column.batch();
        self.hand
            .forge(&mut batch, self.reel.place() / RADIUS, held);
        batch.paint(painter);
        self.hand.mark(ui, column);
        if let Some(grille) = &grille {
            let mut batch = stand.batch();
            grille.fit(&mut batch);
            batch.paint(painter);
        }
    }
}

/// The lines the keys send a focused wheel on: an arrow one line, a page
/// key [`LEAP`].
fn keyed(ui: &egui::Ui, pane: &egui::Response) -> i32 {
    // The arrows turn the wheel; they must not also walk the focus off it.
    ui.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            pane.id,
            egui::EventFilter {
                vertical_arrows: true,
                ..egui::EventFilter::default()
            },
        );
    });
    ui.input(|input| {
        [
            (Key::ArrowUp, 1),
            (Key::ArrowDown, -1),
            (Key::PageUp, LEAP),
            (Key::PageDown, -LEAP),
        ]
        .into_iter()
        .filter(|(key, _)| input.key_pressed(*key))
        .map(|(_, lines)| lines)
        .sum()
    })
}

/// One wheel on a proof sheet: the range it is tried over, and where it
/// stands.
struct Trial {
    legend: &'static str,
    gamut: Gamut,
    figure: f64,
}

/// The three ranges the production number input is shown over.
const TRIALS: [Trial; 3] = [
    Trial {
        legend: "−2…2 · QUANTUM 0.005",
        gamut: Gamut {
            low: -2.0,
            high: 2.0,
            quantum: 0.005,
            places: 3,
        },
        figure: 0.375,
    },
    Trial {
        legend: "0…99 · QUANTUM 1",
        gamut: Gamut {
            low: 0.0,
            high: 99.0,
            quantum: 1.0,
            places: 0,
        },
        figure: 42.0,
    },
    Trial {
        legend: "−1…1 · QUANTUM 0.1 · AT ITS UPPER END",
        gamut: Gamut {
            low: -1.0,
            high: 1.0,
            quantum: 0.1,
            places: 1,
        },
        figure: 1.0,
    },
];

/// One candidate's proof sheet: a wheel over each trial at working size,
/// and the last again at thrice size.
struct Sheet {
    name: &'static str,
    trials: [(Trial, FigureWheel); 3],
    thrice: FigureWheel,
}

impl Sheet {
    fn new(name: &'static str, hand: fn() -> Hand) -> Self {
        Self {
            name,
            trials: TRIALS.map(|trial| (trial, FigureWheel::new(hand()))),
            thrice: FigureWheel::new(hand()),
        }
    }

    /// Every trial abreast, the last under its Lockout Grille when `locked`,
    /// and that last again at thrice size.
    fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        let last = self.trials.len() - 1;
        let _ = ui.horizontal(|ui| {
            for (index, (trial, wheel)) in self.trials.iter_mut().enumerate() {
                let _ = ui.vertical(|ui| {
                    wheel.show(
                        ui,
                        water,
                        (self.name, index),
                        &trial.gamut,
                        1.0,
                        &mut trial.figure,
                        locked && index == last,
                    );
                    let _ = ui.label(TypeRole::Annotation.text(trial.legend).color(chrome::MUTED));
                });
                ui.add_space(14.0);
            }
        });
        ui.add_space(10.0);
        let _ = ui.horizontal(|ui| {
            let _ = ui.label(chrome::eyebrow("AT THRICE SIZE"));
            let (trial, _) = &mut self.trials[last];
            self.thrice.show(
                ui,
                water,
                (self.name, "thrice"),
                &trial.gamut,
                3.0,
                &mut trial.figure,
                locked,
            );
        });
    }
}

/// The figure wheels' proof sheets, one to a candidate.
pub struct FigureWheels {
    rim: Sheet,
    lever: Sheet,
    keys: Sheet,
    glass: Sheet,
}

impl Default for FigureWheels {
    fn default() -> Self {
        Self {
            rim: Sheet::new("rim", Hand::rim),
            lever: Sheet::new("lever", Hand::lever),
            keys: Sheet::new("keys", Hand::keys),
            glass: Sheet::new("glass", Hand::glass),
        }
    }
}

impl FigureWheels {
    pub fn rim(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        self.rim.show(ui, water, locked);
    }

    pub fn lever(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        self.lever.show(ui, water, locked);
    }

    pub fn keys(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        self.keys.show(ui, water, locked);
    }

    pub fn glass(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        self.glass.show(ui, water, locked);
    }
}
