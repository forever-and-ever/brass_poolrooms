#![expect(
    unused_crate_dependencies,
    reason = "the bundle consumes egui, wgpu, and brass_foundry through the crate's version-locked workspace"
)]

//! Brass Poolrooms' bundle of the line's Atelier: every exhibit this chamber
//! furnishes, each at the address the ledger below gives it.
//!
//! The Atelier's shell owns the ontology and draws its navigation; this
//! bundle goes where it is sent and draws exhibits. The address grammar and
//! the placement rule are the line's, in its `docs/atelier.md`.

pub mod exhibits;
mod support;
mod swatch_atelier {
    pub mod alloys;
    pub mod apparatus;
    pub mod figure_wheels;
    pub mod font_raster;
    pub mod forge;
    pub mod instruments;
    pub mod liners;
    pub mod lockout;
    pub mod materials;
    pub mod plaque;
    pub mod plates;
    pub mod positioners;
    pub mod selectors;
    pub mod switchgear;
    pub mod water_cursors;
}

use std::collections::BTreeSet;

use anyhow::Result;
use brass_poolrooms::{
    atelier::FoundryOpticsAtelier,
    chrome::{self, ScrewScroll, TypeRole},
    egui::{self, Align, Layout},
    water::{Surface, Wetness},
};
use exhibits::{
    Checkboxes, Closures, Cursors, Dates, Handles, Legends, Numbers, Pins, Plates as Plate,
    Scrolls, Sliders, Sorts, Symbols, Typography,
};
use support::Gallery;
use swatch_atelier::{
    alloys::Finishes,
    apparatus,
    figure_wheels::FigureWheels,
    font_raster::FontRaster,
    forge::sweep_anvil,
    instruments::Instruments,
    liners,
    lockout::Mount,
    plates::Plates,
    positioners::Positioners,
    selectors::Selectors,
    switchgear::{Fitting, Switchgear, yoke_toggle},
    water_cursors::WaterCursors,
};

/// How much of a page's width an exhibit was built to stand in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Span {
    Half,
    /// The 760 points of the gallery column the production exhibits were
    /// composed in.
    Column,
    Whole,
}

/// One exhibit: where it stands, what it shows, and how.
struct Exhibit {
    /// The page it stands on, as `domain/page`.
    page: &'static str,
    name: &'static str,
    /// The public item it shows. An exhibit with one is production; one
    /// without is experimental.
    subject: Option<&'static str>,
    span: Span,
    /// Whether it can stand under its Lockout Grille, and whether it opens so.
    lock: Option<bool>,
    law: &'static str,
    show: fn(&mut Stock, &mut egui::Ui, &mut Surface, bool),
}

/// The public item an exhibit shows, proven by importing it as a product
/// would have to.
macro_rules! subject {
    () => {
        None
    };
    ($($segment:ident)::+) => {{
        #[allow(unused_imports, reason = "the import is the proof that a product can make it")]
        use brass_poolrooms::$($segment)::+ as _;
        Some(concat!("brass_poolrooms", $("::", stringify!($segment)),+))
    }};
}

macro_rules! subject_text {
    () => {
        ""
    };
    ($($segment:ident)::+) => {
        concat!("brass_poolrooms", $("::", stringify!($segment)),+)
    };
}

/// The bundle's exhibits, and the same table as the text the Atelier's shell
/// reads: a row apiece, `domain/page/exhibit`, a tab, and the subject of a
/// production exhibit.
macro_rules! ledger {
    ($($page:literal {
        $($name:literal [$($subject:ident)::*] $span:ident $lock:expr, $law:expr => $show:expr;)+
    })+) => {
        const EXHIBITS: &[Exhibit] = &[$($(Exhibit {
            page: $page,
            name: $name,
            subject: subject!($($subject)::*),
            span: Span::$span,
            lock: $lock,
            law: $law,
            show: $show,
        },)+)+];
        const LEDGER: &str = concat!($($(
            $page, "/", $name, "\t", subject_text!($($subject)::*), "\n",
        )+)+);
    };
}

/// A production control under the exhibit's lockout: disabled, which is all
/// that production yet makes of it.
fn barred(ui: &mut egui::Ui, locked: bool, add: impl FnOnce(&mut egui::Ui)) {
    let _ = ui.add_enabled_ui(!locked, add);
}

const FREE: Option<bool> = Some(false);
const LOCKED: Option<bool> = Some(true);

ledger! {
    "elements/marks" {
        "type-roles" [chrome::TypeRole] Column None, Typography::LAW
            => |stock, ui, _, _| stock.typography.body(ui);
        "symbols" [chrome::Symbol] Column None, Symbols::LAW
            => |_, ui, water, _| Symbols::catalogue(ui, water);
        "legends" [chrome::Keycap] Column None, Legends::LAW
            => |_, ui, water, _| Legends::legends(ui, water);
        "forge-pin" [chrome::ForgePin] Column None, Pins::LAW
            => |stock, ui, _, _| stock.pins.body(ui);
        "cursors" [chrome::LonginusCursor] Column None, Cursors::LAW
            => |_, ui, _, _| Cursors.body(ui);
        "cast-keycaps" [] Half None,
            "low-profile concave bronze caps, distinct in elevation from a pressable monoglyph · press any key to strike the last"
            => |stock, ui, water, _| stock.plates.keycaps(ui, water);
        "cursor-armory" [] Whole None,
            "six bronze pointers under the one key light, each at native scale and under a 4× loupe · hover a cell to take it up"
            => |stock, ui, water, _| stock.water.cursors(ui, water);
    }
    "elements/buttons" {
        "plate" [chrome::struck_plate] Column FREE, Plate::LAW
            => |_, ui, water, locked| barred(ui, locked, |ui| Plate.body(ui, water));
        "monoglyph" [chrome::Monoglyph] Column FREE,
            "a plunger whose crown carries one mark · latching rests · its disabled pose · bright cut, void, danger and love finishes"
            => |stock, ui, water, locked| barred(ui, locked, |ui| stock.symbols.mechanics(ui, water));
        "corner-close" [chrome::CornerClose] Column FREE, Closures::LAW
            => |stock, ui, water, locked| barred(ui, locked, |ui| stock.closures.body(ui, water));
        "forged-plate" [] Whole FREE,
            "real z-travel · cast socket shadow · latching elevation · inline key-wells · strike and lockout refusal"
            => |stock, ui, water, locked| stock.plates.plates(ui, water, locked);
        "guarded-switch" [] Half None,
            "click to flip the sprung wire hood, then strike the recessed plunger"
            => |stock, ui, water, _| stock.switchgear.guarded(ui, water);
    }
    "elements/switches" {
        "checkbox" [chrome::Checkbox] Column FREE, Checkboxes::LAW
            => |stock, ui, water, locked| barred(ui, locked, |ui| stock.checkboxes.body(ui, water));
        "yoke-toggle" [] Half FREE,
            "click or drag across top dead centre · a yoke across the throw, on a shaft that comes up out of the dark from a pivot fixed beneath the middle of its aperture · the standard casing, and the same sheet driven flush into the aperture · a dished rivet holds each corner of the faceplate · each throw is named on a stamped plaque, pointed at its corner of the casing"
            => |stock, ui, water, locked| stock.switchgear.yoke(ui, water, locked);
    }
    "elements/selectors" {
        "sort-toggle" [chrome::SortToggle] Column FREE, Sorts::LAW
            => |stock, ui, water, locked| barred(ui, locked, |ui| stock.sorts.body(ui, water));
        "runner" [] Whole FREE,
            "for a choice that changes what the page shows: a tab, a mode, a subject · the frame makes the chosen engraving the loudest thing on the rail · click an option, drag the runner, or focus it and use the arrow keys"
            => |stock, ui, water, locked| stock.selectors.runner(ui, water, locked);
        "dial" [] Whole FREE,
            "for an ambient setting, turned seldom and read at a glance · every plaque keeps its full length and equal weight; the nose alone carries the choice · click a plaque, drag the knob, or focus it and use the arrow keys"
            => |stock, ui, water, locked| stock.selectors.dial(ui, water, locked);
        "runner-and-dial" [] Whole None,
            "the value changes at once and each mechanism follows with its own inertia"
            => |stock, ui, water, _| stock.selectors.twin(ui, water);
        "three-throw-toggle" [] Half FREE,
            "the yoke toggle's lever with a third rest at its centre · click to step, or drag"
            => |stock, ui, water, locked| stock.switchgear.tri_toggle(ui, water, locked);
        "gang-switch" [] Half None,
            "pressing one key kicks the seated key back up with an opposing ripple"
            => |stock, ui, water, _| stock.plates.gang_switches(ui, water);
        "drop-shutter" [] Half None,
            "unhook the latched header to cascade engraved slats down over the pool"
            => |stock, ui, water, _| stock.switchgear.drop_shutter(ui, water);
        "barrel-drum" [] Half None,
            "scroll or drag vertically to index through curved facets"
            => |stock, ui, water, _| stock.switchgear.barrel_drum(ui, water);
    }
    "elements/numbers" {
        "number-input" [chrome::NumberInput] Column FREE, Numbers::LAW
            => |stock, ui, water, locked| barred(ui, locked, |ui| stock.numbers.body(ui, water));
        "rail" [chrome::Rail] Column FREE, Sliders::LAW
            => |stock, ui, water, locked| barred(ui, locked, |ui| stock.sliders.body(ui, water));
        "rim-wheel" [] Half FREE,
            "a bronze wheel stamped with a figure at every quantum, turning under a crystal · pinned on its axle, a fluted rim that stands through a slot of its own · roll the rim, click its upper or lower half, or scroll · double-click the crystal to type a figure · past either end of its range the wheel is hatched, and comes up on a sprung stop"
            => |stock, ui, water, locked| stock.wheels.rim(ui, water, locked);
        "lever-wheel" [] Half FREE,
            "the same wheel, run by the toggle's lever sprung to stand straight out · throw it up or down and hold: the harder it is thrown, the faster the wheel runs · a flick, a click or a notch of scroll takes it on one line"
            => |stock, ui, water, locked| stock.wheels.lever(ui, water, locked);
        "key-wheel" [] Half FREE,
            "the same wheel beside two keys, one stroke to a line · press a key, or scroll and watch the key of that way dip"
            => |stock, ui, water, locked| stock.wheels.keys(ui, water, locked);
        "glass-wheel" [] Half FREE,
            "the wheel alone: its crystal fills the casing, and nothing stands beside it for the hand · drag the figures or scroll"
            => |stock, ui, water, locked| stock.wheels.glass(ui, water, locked);
        "vernier-barrel" [] Half None,
            "outer knurled coarse ring (±10) · inner scalloped fine barrel (±0.1) · digit drums that carry momentum"
            => |stock, ui, water, _| stock.positioners.vernier(ui, water);
        "compound-stage" [] Half None,
            "two numbers at once on orthogonal dovetail rails · edge micrometers turn with the travel · double-click springs to origin"
            => |stock, ui, water, _| stock.positioners.stage(ui, water);
        "dual-carriage-rail" [] Whole None,
            "a range held between two carriages · drag one into the other to strike the sprung bumper"
            => |stock, ui, water, _| stock.switchgear.dual_rail(ui, water);
    }
    "elements/dates" {
        "date-spool" [chrome::DateSpool] Column FREE, Dates::LAW
            => |stock, ui, water, locked| barred(ui, locked, |ui| stock.dates.body(ui, water, "atelier-date"));
    }
    "elements/text-fields" {
        "typewriter-aperture" [] Whole None,
            "a sunken platen whose carriage pip follows the line's length · backspace on an empty line strikes the margin stop"
            => |stock, ui, water, _| stock.plates.typewriter(ui, water);
    }
    "elements/indicators" {
        "sight-glass" [] Half None,
            "determinate progress · glass capillaries in bronze collars, a damped meniscus and a floating plumb"
            => |stock, ui, water, _| stock.instruments.sight_glass(ui, water);
        "annunciator" [] Half None,
            "a state lamp: domed glass in a knurled bezel · an unsettled lease radiates into the water until it settles or faults"
            => |stock, ui, water, _| stock.instruments.annunciator(ui, water);
        "galvanometer" [] Half None,
            "an edgewise meter under three dampings: lively, critical, heavy oil"
            => |stock, ui, water, _| stock.instruments.galvanometer(ui, water);
    }
    "elements/structure" {
        "section" [chrome::Section] Column None,
            "a recessed, foldable disclosure, active and locked out · a locked-out body is never evaluated"
            => |_, ui, water, _| Legends::sections(ui, water);
        "screw-scroll" [chrome::ScrewScroll] Column None, Scrolls::LAW
            => |stock, ui, _, _| stock.scrolls.body(ui);
        "drag-handle" [chrome::DragHandle] Column None, Handles::LAW
            => |stock, ui, water, _| stock.handles.body(ui, water);
        "hatch-section" [] Half FREE,
            "a section whose cover turns on a barrel hinge, over one that never opens"
            => |stock, ui, water, locked| stock.plates.hatch(ui, water, locked);
        "lockout-grille" [] Half LOCKED,
            "the checkbox's grille, and the same law carried to a monoglyph and a rail · beneath, a toggle under the grille mounted both ways: its feet screwed to the panel, which is the standard, and its ends riveted to the casing · the SCREWED / RIVETED lever at the head of a page sets which of the two every cased mechanism on it takes when locked · the dial has no casing, and keeps its feet"
            => |stock, ui, water, locked| stock.plates.lockout(ui, water, locked);
        "casing-stock" [] Whole None,
            "the casing's sheet and gaps brought down by stages, every cut casing the same three holes · what each takes from a side as gap, sheet, gap, and the crowns it leaves at 20, 24 and 32 pt, beside today's cast rim · the last two are driven, with no gap outside the sheet"
            => |_, ui, water, _| liners::range(ui, water);
        "bulkhead" [] Whole None,
            "a knurled splitter between two panes · corner brackets and an inspection tag on the right-hand pane · a milled rule above"
            => |stock, ui, water, _| stock.plates.bulkhead(ui, water);
    }
    "medium/optics" {
        "pressings" [] Whole None,
            ""
            => |stock, ui, _, _| stock.optics.show(ui);
    }
    "medium/finishes" {
        "register" [] Whole None,
            "what every sheet below follows: the exposure the table is forged at, and the turn of every knob"
            => |stock, ui, water, _| stock.finishes.register(ui, water);
        "specimens" [] Whole None,
            "every finish of the table on a sphere, a cylinder, a bevelled plaque and a fluted knob, under the one key light"
            => |stock, ui, water, _| stock.finishes.specimens(ui, water);
        "blued-steel" [] Half None,
            "a bronze actuator over a blued-steel rail and rivets, beside the same assembly in bronze alone"
            => |stock, ui, _, _| stock.finishes.blued_steel(ui);
        "patina" [] Half None,
            "verdigris from fresh to wholly oxidised, in quarters"
            => |stock, ui, _, _| stock.finishes.patina(ui);
        "enamels" [] Whole None,
            "the four enamels that carry meaning, and the seven rough pigments they are ground from · click a well to coat the test plunger"
            => |stock, ui, water, _| {
                stock.finishes.enamels(ui);
                ui.add_space(10.0);
                stock.instruments.pigment_wells(ui, water);
            };
    }
    "medium/type" {
        "register" [] Whole None,
            "what the whole glyph atlas is cut under: one weight, one transfer and one type scale at a time"
            => |stock, ui, _, _| stock.raster.register(ui);
        "matrix" [] Whole None,
            "every face under every raster law at Body size · the production pair stands in the hot ink · click a pair to send it to the specimen sheet"
            => |stock, ui, _, _| apparatus::across(ui, "matrix", |ui| stock.raster.matrix(ui));
        "specimen" [] Whole None,
            "one pair at every type role, against the diagnostic lines, the four pixel phases and a live tooltip · judge at actual size, dry"
            => |stock, ui, water, _| apparatus::across(ui, "specimen", |ui| stock.raster.specimen(ui, water));
    }
    "medium/water" {
        "chemistry" [water::Chemistry] Half None,
            "production and three departures from it · the five variables they move act on the whole basin, this page and every other"
            => |stock, ui, water, _| stock.water.chemistry(ui, water);
        "forcing" [water::Surface] Half None,
            "choose a forcing, then click or drag in the basin · beneath it the machines an application calls: the loading raft, the empty drain, a thwack, a radiator"
            => |stock, ui, water, _| stock.water.forcing(ui, water);
        "caustics" [] Half None,
            "wave-convergence light on sunken tiles, drawn here and not yet by the water"
            => |stock, ui, water, _| stock.water.caustics(ui, water);
    }
}

/// The ledger as a custom section of the web bundle, where the build that
/// packs the bundle lifts it out for the shell.
#[cfg(target_arch = "wasm32")]
mod section {
    const fn bytes<const N: usize>(text: &str) -> [u8; N] {
        let mut bytes = [0; N];
        let mut index = 0;
        while index < N {
            bytes[index] = text.as_bytes()[index];
            index += 1;
        }
        bytes
    }

    #[expect(
        unsafe_code,
        reason = "a custom section is bytes the page never loads or runs"
    )]
    #[unsafe(link_section = "atelier-ledger")]
    #[used]
    static LEDGER: [u8; super::LEDGER.len()] = bytes(super::LEDGER);
}

/// Pages that open dry, for pixels judged unrefracted.
const DRY: [&str; 2] = ["medium/optics", TYPE];
const TYPE: &str = "medium/type";
const WATER: &str = "medium/water";

/// The state of every exhibit, kept whether or not its page is in view.
#[derive(Default)]
struct Stock {
    typography: Typography,
    scrolls: Scrolls,
    closures: Closures,
    handles: Handles,
    sorts: Sorts,
    symbols: Symbols,
    pins: Pins,
    numbers: Numbers,
    sliders: Sliders,
    checkboxes: Checkboxes,
    dates: Dates,
    selectors: Selectors,
    plates: Plates,
    switchgear: Switchgear,
    instruments: Instruments,
    positioners: Positioners,
    wheels: FigureWheels,
    finishes: Finishes,
    optics: FoundryOpticsAtelier,
    raster: FontRaster,
    water: WaterCursors,
}

struct Bundle {
    /// The page in view.
    page: &'static str,
    /// The exhibit to bring into view, once.
    seek: Option<&'static str>,
    /// The last summons that named no page of this bundle.
    lost: Option<String>,
    /// Whether the bundle navigates itself: it does until it is sent somewhere.
    strip: bool,
    locked: [bool; EXHIBITS.len()],
    drained: BTreeSet<&'static str>,
    cpu_renderer: Option<String>,
    stock: Stock,
}

impl Default for Bundle {
    fn default() -> Self {
        let cpu_renderer = cpu_renderer();
        Self {
            page: EXHIBITS[0].page,
            seek: None,
            lost: None,
            strip: true,
            locked: std::array::from_fn(|index| EXHIBITS[index].lock == LOCKED),
            // The living water is a hardware workload: on a CPU renderer
            // every page opens dry.
            drained: if cpu_renderer.is_some() {
                EXHIBITS.iter().map(|exhibit| exhibit.page).collect()
            } else {
                DRY.into()
            },
            cpu_renderer,
            stock: Stock::default(),
        }
    }
}

impl Bundle {
    /// Go where a summons sends: `domain/page`, and an exhibit after either
    /// a slash or the hash a full address writes.
    fn go(&mut self, summons: &str, water: &mut Surface) {
        let mut parts = summons.split(['/', '#']).filter(|part| !part.is_empty());
        let (Some(domain), Some(page)) = (parts.next(), parts.next()) else {
            return;
        };
        let Some(page) = EXHIBITS
            .iter()
            .map(|exhibit| exhibit.page)
            .find(|held| held.split_once('/') == Some((domain, page)))
        else {
            self.lost = Some(summons.to_owned());
            return;
        };
        if self.page == WATER && page != WATER {
            WaterCursors::deactivate(water);
        }
        self.page = page;
        self.lost = None;
        self.seek = parts.next().and_then(|name| {
            EXHIBITS
                .iter()
                .find(|exhibit| exhibit.page == page && exhibit.name == name)
                .map(|exhibit| exhibit.name)
        });
    }

    /// The bundle's own pages, for a bundle no shell has sent anywhere: run
    /// natively, opened bare, or sealed.
    fn wayfind(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        use swatch_atelier::plates::gang_switch_bar;

        let mut pages: Vec<&'static str> = EXHIBITS.iter().map(|exhibit| exhibit.page).collect();
        pages.dedup();
        let (domain, _) = self.page.split_once('/').unwrap_or_default();
        let mut domains: Vec<&str> = pages
            .iter()
            .filter_map(|page| page.split_once('/'))
            .map(|(domain, _)| domain)
            .collect();
        domains.dedup();
        let fellows: Vec<&'static str> = pages
            .iter()
            .copied()
            .filter(|page| page.split_once('/').is_some_and(|(held, _)| held == domain))
            .collect();
        let bar = |ui: &mut egui::Ui, water: &mut Surface, names: Vec<&str>, at: &str| {
            let labels: Vec<String> = names.iter().map(|name| apparatus::spoken(name)).collect();
            let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
            let mut active = names.iter().position(|name| *name == at).unwrap_or(0);
            let _ = gang_switch_bar(
                ui,
                water,
                ("strip", names.len()),
                &labels,
                &mut active,
                true,
            );
            active
        };
        let chosen = bar(ui, water, domains.clone(), domain);
        if domains[chosen] != domain {
            let first = pages
                .iter()
                .find(|page| page.starts_with(&format!("{}/", domains[chosen])))
                .copied()
                .unwrap_or(self.page);
            self.go(first, water);
            return;
        }
        ui.add_space(4.0);
        let leaves: Vec<&str> = fellows
            .iter()
            .filter_map(|page| page.split_once('/'))
            .map(|(_, leaf)| leaf)
            .collect();
        let (_, leaf) = self.page.split_once('/').unwrap_or_default();
        let chosen = bar(ui, water, leaves, leaf);
        if fellows[chosen] != self.page {
            self.go(fellows[chosen], water);
        }
    }

    /// The page in view: its production exhibits, then its experimental
    /// ones, two abreast where both were built for half the width.
    fn sheet(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let on_page = |production: bool| {
            let page = self.page;
            (0..EXHIBITS.len()).filter(move |&index| {
                EXHIBITS[index].page == page && EXHIBITS[index].subject.is_some() == production
            })
        };
        /// The narrowest page on which two half exhibits stand abreast.
        const ABREAST: f32 = 1_100.0;
        let order: Vec<usize> = on_page(true).chain(on_page(false)).collect();
        let mut rest = order.as_slice();
        while let [index, tail @ ..] = rest {
            rest = tail;
            if EXHIBITS[*index].span == Span::Half && ui.available_width() >= ABREAST {
                let fellow = tail
                    .first()
                    .copied()
                    .filter(|&next| EXHIBITS[next].span == Span::Half);
                if fellow.is_some() {
                    rest = &tail[1..];
                }
                ui.columns(2, |columns| {
                    let [left, right] = columns else {
                        return;
                    };
                    self.stand(left, water, *index);
                    if let Some(fellow) = fellow {
                        self.stand(right, water, fellow);
                    }
                });
            } else {
                self.stand(ui, water, *index);
            }
            ui.add_space(12.0);
        }
    }

    fn stand(&mut self, ui: &mut egui::Ui, water: &mut Surface, index: usize) {
        let exhibit = &EXHIBITS[index];
        let locked = self.locked[index];
        let stock = &mut self.stock;
        let rect = apparatus::exhibit(
            ui,
            water,
            exhibit.name,
            exhibit.subject,
            exhibit.law,
            exhibit.lock.map(|_| &mut self.locked[index]),
            |ui, water| {
                if exhibit.span == Span::Column {
                    let _ = ui.scope(|ui| {
                        ui.set_max_width(ui.available_width().min(760.0));
                        (exhibit.show)(stock, ui, water, locked);
                    });
                } else {
                    (exhibit.show)(stock, ui, water, locked);
                }
            },
        );
        if self.seek == Some(exhibit.name) {
            ui.scroll_to_rect(rect, Some(Align::TOP));
            self.seek = None;
        }
    }
}

impl Gallery for Bundle {
    const TITLE: &'static str = "Poolrooms · atelier";
    const SIZE: [f64; 2] = [1_340.0, 960.0];

    fn install(&self, ctx: &egui::Context) {
        self.stock.raster.install(ctx);
        FontRaster::restore_production_transfer(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        sweep_anvil();
        if let Some(summons) = support::summons() {
            self.strip = false;
            self.go(&summons, water);
        }
        water.set_wetness(if self.drained.contains(self.page) {
            Wetness::Dry
        } else {
            Wetness::Wet
        });
        if self.page == TYPE {
            self.stock.raster.apply_transfer(ui.ctx());
        } else {
            FontRaster::restore_production_transfer(ui.ctx());
        }

        let _panel = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(chrome::PAGE).inner_margin(20))
            .show(ui, |ui| {
                let _ = ui.horizontal(|ui| {
                    let _ = ui.vertical(|ui| {
                        if self.strip {
                            self.wayfind(ui, water);
                        }
                        if let Some(lost) = &self.lost {
                            let _ = ui.label(
                                TypeRole::Annotation
                                    .text(format!("NO PAGE OF THIS BUNDLE STANDS AT {lost}"))
                                    .color(chrome::HOT),
                            );
                        }
                        if let Some(renderer) = &self.cpu_renderer {
                            let _ = ui.label(
                                TypeRole::Annotation
                                    .text(format!(
                                        "CPU RENDERER · {} · EVERY PAGE OPENS DRY · LIVING WATER WANTS A HARDWARE WEBGPU ADAPTER",
                                        renderer.to_uppercase(),
                                    ))
                                    .color(chrome::HOT),
                            );
                        }
                    });
                    let _ = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut wet = !self.drained.contains(self.page);
                        let _ = yoke_toggle(
                            ui,
                            water,
                            "basin",
                            &mut wet,
                            Fitting::free(["WET", "DRY"]),
                        );
                        if wet {
                            let _ = self.drained.remove(self.page);
                        } else {
                            let _ = self.drained.insert(self.page);
                        }
                        // While the grille's two mountings are compared, a
                        // page with anything to lock carries their lever.
                        let lockable = |exhibit: &Exhibit| {
                            exhibit.page == self.page && exhibit.lock.is_some()
                        };
                        if EXHIBITS.iter().any(lockable) {
                            ui.add_space(10.0);
                            let mut screwed = Mount::standing(ui.ctx()) == Mount::Screwed;
                            let legends = Fitting::free(["SCREWED", "RIVETED"]);
                            if yoke_toggle(ui, water, "mount", &mut screwed, legends) {
                                let mount = if screwed {
                                    Mount::Screwed
                                } else {
                                    Mount::Riveted
                                };
                                mount.stand(ui.ctx());
                            }
                        }
                    });
                });
                ui.add_space(8.0);
                let _scroll = ScrewScroll::vertical()
                    .id_salt(("atelier", self.page))
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        // A sheet is no wider than its page, nor than reads well.
                        ui.set_max_width(ui.available_width().min(1_280.0));
                        self.sheet(ui, water);
                        ui.add_space(28.0);
                    });
            });
    }
}

/// The CPU renderer this page booted on, as its boot script judged the
/// adapter. A native run is never judged: there a CPU renderer is the
/// hermetic proof rig.
fn cpu_renderer() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let verdict = web_sys::window()?
            .document()?
            .document_element()?
            .get_attribute("data-webgpu-software")?;
        (verdict != "hardware").then_some(verdict)
    }
    #[cfg(not(target_arch = "wasm32"))]
    None
}

fn main() -> Result<()> {
    // Natively the ledger is asked for by name; on the web the build lifts it
    // out of the bundle.
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--ledger") {
        print!("{LEDGER}");
        return Ok(());
    }
    support::run(Bundle::default())
}
