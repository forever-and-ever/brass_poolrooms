//! A square plunger whose one engraved glyph is its entire label. It may return
//! after activation or remain at a lower boolean latch.
//! Crown, bevel, skirt, projection, illumination, and directional shadow are
//! compiled from a three-dimensional foundry model; runtime selects a pose and
//! integrates the stiff return spring.

#![deny(missing_docs)]

use std::ops::Deref;

use egui::{
    Atom, Button, CursorIcon, FontId, Pos2, Rect, Response, Sense, Vec2, WidgetInfo, WidgetType,
};

#[cfg(feature = "foundry-atelier")]
use super::relief::{Relief, Strike};
use super::{MechanismSize, Symbol, foundry};

use super::mechanism::{CouplingPorts, CouplingTarget, sealed};
use super::plunger::{
    self, BakedLockoutGrille, BakedMesh, BakedPose, BakedShadow, BakedVertex, LockoutGrilleCache,
    PlungerWake, SpringLaw,
};

const ETCH_INK_PER_CROWN: f32 = 0.68;
/// A proud mark's ink per crown, and the brass rim left round its field.
#[cfg(feature = "foundry-atelier")]
const CAMEO_INK_PER_CROWN: f32 = 0.60;
#[cfg(feature = "foundry-atelier")]
const CAMEO_RIM: f32 = 1.0;
const BRIGHT_CUT_DEPTH: f32 = 0.72;
const FLAT_CUT_DEPTH: f32 = 0.96;
const SPRING_LAW: SpringLaw = SpringLaw {
    stiffness: 2_400.0,
    damping: 68.0,
    restitution: 0.12,
    floor: baked::POSE_MIN,
    ceiling: baked::POSE_MAX,
};

#[derive(Clone, Copy)]
struct BakedMonoglyphGauge {
    side: u8,
    socket_half: f32,
    top_half: f32,
    body_half: f32,
    lockout_grille: BakedLockoutGrille,
    socket: BakedMesh,
    poses: &'static [BakedPose],
}

mod baked {
    use super::{
        BakedLockoutGrille, BakedMesh, BakedMonoglyphGauge, BakedPose, BakedShadow, BakedVertex,
    };

    include!(concat!(env!("OUT_DIR"), "/monoglyph_atlas.rs"));
}

/// Material and cutter treatment applied to a monoglyph's mark.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum MonoglyphFinish {
    /// A shallow action cut with an illuminated fresh-bronze wall and soot keyline.
    #[default]
    BrightCut,
    /// A steep, flat-bottomed engraving whose floor is soot black.
    Void,
    /// A steep, flat-bottomed engraving filled with soot-keyed vermilion paint.
    Danger,
    /// A steep, flat-bottomed engraving filled with soot-keyed deep-pink paint.
    Love,
}

impl MonoglyphFinish {
    /// Complete finish register in stable gallery order.
    pub const ALL: [Self; 4] = [Self::BrightCut, Self::Void, Self::Danger, Self::Love];

    /// Stable material name for galleries and instrumentation.
    pub const fn name(self) -> &'static str {
        match self {
            Self::BrightCut => "BRIGHT CUT",
            Self::Void => "VOID",
            Self::Danger => "DANGER",
            Self::Love => "LOVE",
        }
    }

    const fn depth(self) -> f32 {
        match self {
            Self::BrightCut => BRIGHT_CUT_DEPTH,
            Self::Void | Self::Danger | Self::Love => FLAT_CUT_DEPTH,
        }
    }

    fn exposure(self, elevation: f32) -> f32 {
        let shade = foundry::law::monoglyph_shade(elevation);
        match self {
            Self::BrightCut => shade.bright_cut,
            Self::Void => shade.void,
            Self::Danger => shade.danger,
            Self::Love => shade.love,
        }
    }
}

/// A square Poolrooms button carrying exactly one engraved glyph.
///
/// The `char` constructor makes the one-glyph boundary structural: text labels
/// and rectangular actions cannot accidentally enter this mechanism.
/// [`Monoglyph::symbol`] selects common action marks from the typed Poolrooms
/// armory so their Unicode scalar and S/M/L typography cannot drift between
/// applications. Pointer pressure plunges the flat crown into its black
/// socket; release excites a stiff underdamped spring that makes one small
/// return bounce.
/// [`Monoglyph::show_latched`] binds the same mechanism to a boolean state: the
/// selected state rests at a lower latch while pointer pressure retains a
/// deeper overtravel stroke.
/// [`Monoglyph::struck`] drives the same crown through a strike it did not
/// sense itself, such as the keyboard shortcut of the command it presents.
/// A locked-out mechanism retains its live mark and crown position beneath a
/// fixed-stock Lockout Grille.
/// [`Monoglyph::size`] selects one of the exact gauges admitted by
/// [`MechanismSize`].
///
/// # Example
///
/// ```
/// use brass_poolrooms::{chrome::{Monoglyph, Symbol}, egui};
///
/// fn decrement(ui: &mut egui::Ui) -> bool {
///     Monoglyph::symbol(Symbol::Decrement).show(ui).clicked()
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Monoglyph {
    glyph: char,
    size: MechanismSize,
    finish: MonoglyphFinish,
    symbol: Option<Symbol>,
    focusable: bool,
    struck: bool,
    soot_keyline: foundry::SootKeyline,
}

impl Monoglyph {
    /// Forge a momentary button around one Unicode scalar.
    pub const fn new(glyph: char) -> Self {
        Self {
            glyph,
            size: MechanismSize::Large,
            finish: MonoglyphFinish::BrightCut,
            symbol: None,
            focusable: true,
            struck: false,
            soot_keyline: foundry::SootKeyline::PRODUCTION,
        }
    }

    /// Forge one canonical action mark from the shared symbology armory.
    ///
    /// The selected [`MechanismSize`] remains the sole typographic gauge:
    /// equal symbols at equal sizes therefore have identical glyph, font,
    /// crown, relief, and motion. The symbol's semantic finish default is
    /// selected from the armory's closed lookup table.
    pub const fn symbol(symbol: Symbol) -> Self {
        Self {
            glyph: symbol.glyph(),
            size: MechanismSize::Large,
            finish: symbol.default_finish(),
            symbol: Some(symbol),
            focusable: true,
            struck: false,
            soot_keyline: foundry::SootKeyline::PRODUCTION,
        }
    }

    /// Select a build-time forged square footprint.
    ///
    /// # Panics
    ///
    /// Panics when `size` lies below the [`Symbol::least_gauge`] of the armory
    /// mark this monoglyph carries: its die is not cut that small. A raw
    /// glyph from [`Monoglyph::new`] answers to its application alone.
    pub const fn size(mut self, size: MechanismSize) -> Self {
        if let Some(symbol) = self.symbol {
            assert!(
                size.atlas_index() >= symbol.least_gauge().atlas_index(),
                "this armory mark is not cut for so small a gauge; see Symbol::least_gauge"
            );
        }
        self.size = size;
        self
    }

    /// Override the raw-glyph or semantic-symbol finish.
    ///
    /// This is deliberately applied after [`Monoglyph::symbol`] resolves the
    /// armory default, so a destructive symbol may be rendered in another
    /// material when its local meaning demands it.
    pub const fn finish(mut self, finish: MonoglyphFinish) -> Self {
        self.finish = finish;
        self
    }

    /// Include or omit this actuator from keyboard focus traversal.
    ///
    /// Pointer activation remains available when focus is omitted. This is
    /// intended for redundant boundary actuators whose command already has a
    /// keyboard binding and whose presence must not perturb application
    /// navigation.
    pub const fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Plunge through one synthetic press for a strike this frame.
    ///
    /// A strike reaches the mechanism from outside its own sensing, such as the
    /// keyboard shortcut of the command it presents. The crown moves exactly as
    /// it does for keyboard activation; the response never reports the strike as
    /// a click, because its owner has already dispatched it. A locked-out
    /// mechanism does not move.
    pub const fn struck(mut self, struck: bool) -> Self {
        self.struck = struck;
        self
    }

    /// Lay out, actuate, and paint the complete square mechanism.
    ///
    /// The response dereferences to [`egui::Response`] and carries the signed
    /// volume swept by the button during this frame. Pass it to
    /// `water::Surface::monoglyph` during the same UI pass to couple the plunge
    /// and return stroke into the active water world.
    pub fn show(self, ui: &mut egui::Ui) -> MonoglyphResponse {
        self.show_with_latch(ui, None)
    }

    /// Lay out and actuate the mechanism as a two-state latching button.
    ///
    /// Activation mutates `latched` immediately, marks the ordinary egui
    /// response as changed, and reports checkbox accessibility semantics. The
    /// selected crown remains visibly seated until a later activation releases
    /// it. Water coupling is identical to [`Monoglyph::show`].
    pub fn show_latched(self, ui: &mut egui::Ui, latched: &mut bool) -> MonoglyphResponse {
        self.show_with_latch(ui, Some(latched))
    }

    fn show_with_latch(self, ui: &mut egui::Ui, latch: Option<&mut bool>) -> MonoglyphResponse {
        let (atlas, gauge) = self.gauge();
        let sense = if self.focusable {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::splat(self.size.side()), sense);
        let enabled = ui.is_enabled();
        if enabled {
            response = response.on_hover_cursor(CursorIcon::PointingHand);
        }
        let activated = super::exact_activation(ui, &response);
        let actuated = activated || (self.struck && enabled);
        let label = self
            .symbol
            .map_or_else(|| self.glyph.to_string(), |symbol| symbol.name().to_owned());
        let motion = if let Some(latched) = latch {
            if activated {
                *latched = !*latched;
                response.mark_changed();
            }
            response.widget_info(|| {
                WidgetInfo::selected(WidgetType::Checkbox, enabled, *latched, label.clone())
            });
            plunger::latching_motion(
                ui,
                &response,
                enabled,
                actuated,
                *latched,
                baked::REST,
                baked::LATCH,
                baked::PRESS,
                -42.0 * self.size.side() / MechanismSize::Large.side(),
                SPRING_LAW,
            )
        } else {
            response
                .widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label.clone()));
            plunger::momentary_motion(
                ui,
                &response,
                enabled,
                actuated,
                baked::REST,
                baked::PRESS,
                SPRING_LAW,
            )
        };
        let anatomy = plunger::MomentaryAnatomy::new(
            rect,
            self.size.side(),
            gauge.socket_half,
            gauge.body_half,
            ui.pixels_per_point(),
        );
        let pose = plunger::pose_index(
            motion.position,
            baked::POSE_MIN,
            baked::POSE_MAX,
            gauge.poses.len(),
        );
        let lockout_grille = ui.ctx().data_mut(|data| {
            data.get_temp_mut_or_default::<LockoutGrilleCache>(
                response.id.with("compiled-lockout-grille"),
            )
            .prepare(
                anatomy.socket.center(),
                atlas,
                gauge.lockout_grille,
                pose,
                gauge.poses[pose].elevation,
                baked::SHADOW_EYE_Z,
                baked::SHADOW_SLOPE,
                !enabled,
            )
        });
        let mut painter = ui.painter().clone();
        if !enabled {
            painter.set_opacity(1.0);
        }
        lockout_grille.paint_floor(&painter, anatomy.assembly.expand(2.0));
        plunger::paint_momentary(
            ui,
            &painter,
            anatomy,
            motion.position,
            response.id,
            response.has_focus(),
            atlas,
            gauge.socket,
            gauge.poses,
            baked::POSE_MIN,
            baked::POSE_MAX,
            |painter, aperture, origin| {
                etch(
                    painter,
                    aperture,
                    origin,
                    self.glyph,
                    self.finish,
                    self.soot_keyline,
                    motion.position,
                    gauge.top_half,
                );
            },
        );
        lockout_grille.paint_crown(&painter, anatomy.assembly.expand(2.0));
        super::tension(ui, &response);

        MonoglyphResponse {
            wake: MonoglyphWake::new(anatomy.button, motion.travel),
            response,
            elevation: motion.position,
            ports: CouplingPorts::around(anatomy.socket),
            activated,
        }
    }

    /// Embed the mechanism's resting pose as an inert legend inside `button`.
    ///
    /// The monoglyph remains part of the enclosing button's allocation and
    /// interaction surface; it does not introduce a nested actuator or focus
    /// stop. The full selected mechanism gauge terminates the parent plate: its
    /// casing replaces the plate's trailing frame rather than sitting inside
    /// it. The gap to the command label equals the vertical frame inset.
    pub fn show_in(self, ui: &mut egui::Ui, button: Button<'_>) -> Response {
        let (atlas, gauge) = self.gauge();
        let side = self.size.side();
        let padding = ui.spacing().button_padding;
        let terminal_reservation = Vec2::new(side - padding.x, side);
        assert!(
            terminal_reservation.x > 0.0,
            "button padding cannot consume a monoglyph gauge"
        );
        let id = ui.next_auto_id().with("inline-monoglyph");
        let layout = button
            .small()
            .right_text(Atom::custom(id, terminal_reservation))
            .gap(padding.y)
            .atom_ui(ui);
        if let Some(atom) = layout.rect(id) {
            let rect = Rect::from_min_size(atom.left_top(), Vec2::splat(side));
            assert_eq!(
                rect.size(),
                Vec2::splat(self.size.side()),
                "an inline monoglyph must retain its complete gauge envelope"
            );
            assert!(
                layout.response.rect.contains_rect(rect),
                "a button must allocate the inline monoglyph's complete gauge envelope"
            );
            let anatomy = plunger::MomentaryAnatomy::new(
                rect,
                side,
                gauge.socket_half,
                gauge.body_half,
                ui.pixels_per_point(),
            );
            let lockout_grille = ui.ctx().data_mut(|data| {
                let pose = plunger::pose_index(
                    baked::REST,
                    baked::POSE_MIN,
                    baked::POSE_MAX,
                    gauge.poses.len(),
                );
                data.get_temp_mut_or_default::<LockoutGrilleCache>(
                    id.with("compiled-lockout-grille"),
                )
                .prepare(
                    anatomy.socket.center(),
                    atlas,
                    gauge.lockout_grille,
                    pose,
                    gauge.poses[pose].elevation,
                    baked::SHADOW_EYE_Z,
                    baked::SHADOW_SLOPE,
                    !ui.is_enabled(),
                )
            });
            let mut painter = ui.painter().clone();
            if !ui.is_enabled() {
                painter.set_opacity(1.0);
            }
            let plate_erasure = Rect::from_min_max(
                Pos2::new(
                    anatomy.assembly.left() + foundry::law::MOMENTARY_CASING_INSET,
                    layout.response.rect.top(),
                ),
                layout.response.rect.right_bottom(),
            );
            let _erased_wrap = painter.rect_filled(plate_erasure, 0.0, ui.visuals().panel_fill);
            lockout_grille.paint_floor(&painter, anatomy.assembly.expand(2.0));
            plunger::paint_momentary(
                ui,
                &painter,
                anatomy,
                baked::REST,
                id,
                false,
                atlas,
                gauge.socket,
                gauge.poses,
                baked::POSE_MIN,
                baked::POSE_MAX,
                |painter, aperture, origin| {
                    etch(
                        painter,
                        aperture,
                        origin,
                        self.glyph,
                        self.finish,
                        self.soot_keyline,
                        baked::REST,
                        gauge.top_half,
                    );
                },
            );
            lockout_grille.paint_crown(&painter, anatomy.assembly.expand(2.0));
        }
        layout.response
    }

    fn gauge(self) -> (usize, BakedMonoglyphGauge) {
        let atlas = self.size.atlas_index();
        let gauge = baked::GAUGES[atlas];
        let law = foundry::law::momentary_gauge(gauge.side);
        debug_assert_eq!(gauge.side, self.size.side() as u8);
        debug_assert_eq!(gauge.socket_half, law.socket_half);
        debug_assert_eq!(gauge.top_half, law.top_half);
        debug_assert_eq!(gauge.body_half, law.body_half);
        (atlas, gauge)
    }
}

#[must_use = "the response carries both egui state and displaced-water volume"]
/// Interaction state and displaced-water geometry from one [`Monoglyph`] frame.
pub struct MonoglyphResponse {
    response: Response,
    wake: Option<MonoglyphWake>,
    elevation: f32,
    ports: CouplingPorts,
    activated: bool,
}

impl MonoglyphResponse {
    /// Whether pointer, accessibility, or exact keyboard activation fired it.
    pub const fn clicked(&self) -> bool {
        self.activated
    }

    /// The plunger volume swept since the preceding frame, if it moved.
    pub fn wake(&self) -> Option<MonoglyphWake> {
        self.wake
    }

    /// Current crown elevation normal to the faceplate, in logical points.
    pub fn elevation(&self) -> f32 {
        self.elevation
    }

    /// Attach a tooltip while retaining the mechanism's physical response.
    ///
    /// Unstyled text is a terse [`super::TypeRole::Label`]. Pass explicitly
    /// styled [`super::TypeRole::Body`] text for substantive hover help.
    pub fn on_hover_text(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.response = self
            .response
            .on_hover_text(super::typography::label_hover_text(text));
        self
    }

    /// Discard physical displacement and return the ordinary egui response.
    pub fn into_response(self) -> Response {
        self.response
    }
}

impl Deref for MonoglyphResponse {
    type Target = Response;

    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

impl sealed::Sealed for MonoglyphResponse {}

impl CouplingTarget for MonoglyphResponse {
    fn coupling_ports(&self) -> CouplingPorts {
        self.ports
    }
}

/// Signed swept volume from a monoglyph plunger.
pub type MonoglyphWake = PlungerWake;

fn etch(
    painter: &egui::Painter,
    clip: Rect,
    origin: Pos2,
    glyph: char,
    finish: MonoglyphFinish,
    soot_keyline: foundry::SootKeyline,
    elevation: f32,
    top_half: f32,
) {
    let depth = finish.depth();
    let exposure = finish.exposure(elevation);
    let floor_scale = foundry::perspective_scale(elevation - depth);
    let galley = inscription(painter, glyph, top_half * 2.0 * floor_scale);
    let pos = origin - galley.mesh_bounds.center().to_vec2();
    match finish {
        MonoglyphFinish::BrightCut => {
            foundry::bright_cut_etch(
                painter,
                clip,
                pos,
                galley,
                elevation,
                depth,
                exposure,
                soot_keyline,
            );
        }
        MonoglyphFinish::Void => {
            foundry::flat_cut_etch(
                painter,
                clip,
                pos,
                galley,
                elevation,
                depth,
                foundry::EngravingFloor::Void,
                exposure,
                soot_keyline,
            );
        }
        MonoglyphFinish::Danger => {
            foundry::flat_cut_etch(
                painter,
                clip,
                pos,
                galley,
                elevation,
                depth,
                foundry::EngravingFloor::Danger(glyph as u32),
                exposure,
                soot_keyline,
            );
        }
        MonoglyphFinish::Love => {
            foundry::flat_cut_etch(
                painter,
                clip,
                pos,
                galley,
                elevation,
                depth,
                foundry::EngravingFloor::Love(glyph as u32),
                exposure,
                soot_keyline,
            );
        }
    }
}

#[cfg(feature = "foundry-atelier")]
pub(crate) fn paint_study_etch(
    painter: &egui::Painter,
    clip: Rect,
    origin: Pos2,
    glyph: char,
    finish: MonoglyphFinish,
    treatment: foundry::StudyEtch,
    elevation: f32,
    top_half: f32,
) {
    let depth = finish.depth();
    let floor_scale = foundry::perspective_scale(elevation - depth);
    let floor = match finish {
        MonoglyphFinish::BrightCut => foundry::StudyFloor::Bright,
        MonoglyphFinish::Void => foundry::StudyFloor::Void,
        MonoglyphFinish::Danger => foundry::StudyFloor::Danger(glyph as u32),
        MonoglyphFinish::Love => foundry::StudyFloor::Love(glyph as u32),
    };
    let crown = top_half * 2.0 * floor_scale;
    let enamelled = matches!(
        floor,
        foundry::StudyFloor::Danger(_) | foundry::StudyFloor::Love(_)
    );
    let relief = match treatment.topology {
        foundry::DieTopology::Radiused => Some(false),
        foundry::DieTopology::Raised => Some(true),
        foundry::DieTopology::Hybrid => Some(enamelled),
        _ => None,
    };
    if let Some(cameo) = relief {
        let (relief, ink) = if cameo {
            let field = crown - 2.0 * CAMEO_RIM;
            (Relief::Cameo { field }, CAMEO_INK_PER_CROWN)
        } else {
            (Relief::Intaglio, ETCH_INK_PER_CROWN)
        };
        super::relief::paint(
            painter,
            clip,
            origin,
            Strike {
                glyph,
                extent: crown * ink,
                relief,
                floor,
                stock: treatment.stock,
                soot: treatment.keyline,
            },
        );
        return;
    }
    let galley = inscription(painter, glyph, crown);
    let pos = origin - galley.mesh_bounds.center().to_vec2();
    foundry::study_etch(painter, clip, pos, galley, treatment, floor);
}

#[allow(
    clippy::disallowed_methods,
    reason = "the crown fits visible ink, independently of a face's inline em and sidebearings"
)]
fn inscription(painter: &egui::Painter, glyph: char, crown: f32) -> std::sync::Arc<egui::Galley> {
    // The fixed-size measurement is cached by egui. Rasterize again at the
    // final physical size; never stretch a small glyph's texture or mesh.
    const PROBE_EM: f32 = 64.0;
    let ink = painter.layout_no_wrap(
        glyph.to_string(),
        FontId::monospace(PROBE_EM),
        egui::Color32::PLACEHOLDER,
    );
    let extent = ink.mesh_bounds.size().max_elem().max(1.0);
    painter.layout_no_wrap(
        glyph.to_string(),
        FontId::monospace(PROBE_EM * crown * ETCH_INK_PER_CROWN / extent),
        egui::Color32::PLACEHOLDER,
    )
}
