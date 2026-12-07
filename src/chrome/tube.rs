//! The Tube: the face of a cathode-ray tube seen through a window in the
//! panel, and what its beam writes there.
//!
//! The making. A rectangular window is cut in the panel, its corners barely
//! broken and its edge filed square; the edge catches the key light as one
//! line. Behind it a penetron tube is mounted face forward: one beam whose
//! accelerating voltage selects among phosphors laid in layers on the inside
//! of the face, so a picture is written in several colours without a mask.
//! The beam is swept in a raster, and the dark rows between its lines show at
//! every third device row. The face is curved glass that turns away from the
//! eye toward its edge, so the picture falls into shadow there. The phosphor
//! settles with a still grain, which shifts when the picture is rewritten
//! from new numbers.
//!
//! What the beam writes belongs to the consumer: strokes, bands and
//! lettering, each with a [`Pen`] that names its [`Phosphor`], its beam
//! current ([`Weight`]) and a modulation of that current. A bright spot
//! excites the phosphor round it as well, so a bright stroke blooms.
//!
//! Debt: the window is not yet cased with a Liner, because production chrome
//! has no Liner that stretches to an arbitrary span.

use std::sync::Arc;

use egui::{
    Align2, Color32, Galley, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Style, Vec2,
    pos2, vec2,
};

use super::{EDGE_STRONG, TEXT, TypeRole};

const FACE: Color32 = Color32::from_rgb(5, 11, 11);
const SCANLINE: Color32 = Color32::from_black_alpha(44);
const RIM: Color32 = Color32::from_black_alpha(84);
const GRAIN: Color32 = Color32::from_rgb(190, 255, 225);
/// Square points of face to one fleck of grain, and the most flecks drawn.
const GRAIN_SPARSITY: f32 = 640.0;
const GRAIN_MOST: f32 = 2000.0;
/// How long a rewritten stroke stays overdriven, in seconds, and how fast the
/// overdrive decays.
const AFTERGLOW_SPAN: f32 = 1.5;
const AFTERGLOW_DECAY: f32 = 0.45;
const AFTERGLOW_PEAK: f32 = 1.6;

/// One phosphor of the face, or the colour of a ruling.
///
/// [`Phosphor::SWEEPS`] stay apart to an eye without red cones or without
/// green: no pair is closer than 0.13 in Oklab under Machado's simulation of
/// protanopia and of deuteranopia. A new sweep phosphor keeps that distance
/// from the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phosphor {
    /// Warm orange.
    Amber,
    /// Blue-green.
    Jade,
    /// Pink.
    Rose,
    /// Pale blue.
    Azure,
    /// The near-white of lettering that names no sweep.
    Pale,
    /// The green of a graticule's figures and names.
    Legend,
    /// The dim green of a graticule's rulings.
    Ruling,
}

impl Phosphor {
    /// The phosphors sweeps are told apart by, in order of use.
    pub const SWEEPS: [Self; 4] = [Self::Amber, Self::Jade, Self::Rose, Self::Azure];

    /// The name 0.16.4 gave [`Self::SWEEPS`].
    #[deprecated(since = "0.16.5", note = "use Phosphor::SWEEPS; removed in 0.17")]
    pub const TRACES: [Self; 4] = Self::SWEEPS;

    /// The name 0.16.4 gave [`Self::sweep`].
    #[deprecated(since = "0.16.5", note = "use Phosphor::sweep; removed in 0.17")]
    pub const fn trace(index: usize) -> Self {
        Self::sweep(index)
    }

    /// The phosphor of the `index`th sweep, cycling through [`Self::SWEEPS`].
    pub const fn sweep(index: usize) -> Self {
        Self::SWEEPS[index % Self::SWEEPS.len()]
    }

    /// The colour this phosphor glows at full current.
    pub const fn ink(self) -> Color32 {
        match self {
            Self::Amber => Color32::from_rgb(255, 186, 73),
            Self::Jade => Color32::from_rgb(96, 255, 198),
            Self::Rose => Color32::from_rgb(255, 102, 140),
            Self::Azure => Color32::from_rgb(120, 196, 255),
            Self::Pale => TEXT,
            Self::Legend => Color32::from_rgb(118, 184, 162),
            Self::Ruling => Color32::from_rgb(64, 110, 100),
        }
    }

    fn lit(self, alpha: f32) -> Color32 {
        let ink = self.ink();
        Color32::from_rgba_unmultiplied(ink.r(), ink.g(), ink.b(), byte(alpha))
    }
}

/// A beam current. A brighter beam blooms wider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weight {
    /// Rulings, outlines of what is secondary.
    Faint,
    /// Ordinary strokes.
    Plain,
    /// The line a reader follows.
    Bright,
}

impl Weight {
    /// Strokes from widest and faintest to the core: points wide, alpha.
    const fn passes(self) -> &'static [(f32, f32)] {
        match self {
            Self::Faint => &[(1.0, 120.0)],
            Self::Plain => &[(3.2, 30.0), (1.2, 215.0)],
            Self::Bright => &[(7.0, 18.0), (3.5, 60.0), (1.6, 255.0)],
        }
    }

    const fn alpha(self) -> f32 {
        match self {
            Self::Faint => 120.0,
            Self::Plain => 215.0,
            Self::Bright => 255.0,
        }
    }
}

/// How the beam writes one figure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen {
    /// The phosphor written.
    pub phosphor: Phosphor,
    /// The beam current.
    pub weight: Weight,
    /// The beam current's modulation: 1 is ordinary, below 1 dims the
    /// figure, above 1 overdrives it and widens its bloom.
    pub intensity: f32,
}

impl Pen {
    /// A pen at ordinary intensity.
    pub const fn new(phosphor: Phosphor, weight: Weight) -> Self {
        Self {
            phosphor,
            weight,
            intensity: 1.0,
        }
    }

    /// This pen with its current modulated by `intensity`.
    #[must_use]
    pub const fn intensity(self, intensity: f32) -> Self {
        Self { intensity, ..self }
    }

    fn colour(self, alpha: f32) -> Color32 {
        self.phosphor.lit(alpha * self.intensity)
    }
}

/// The intensity of a stroke rewritten `age` seconds ago: the beam is
/// overdriven on what changed and brought back to ordinary current over
/// [`AFTERGLOW_SPAN`] seconds. `None` once it has settled.
pub fn afterglow(age: f32) -> Option<f32> {
    (0.0..AFTERGLOW_SPAN)
        .contains(&age)
        .then(|| AFTERGLOW_PEAK.mul_add((-age / AFTERGLOW_DECAY).exp(), 1.0))
}

/// One quantity over a run of positions on the face: a line, and optionally
/// an inner and an outer band about it, each given as its lower and upper
/// edge with one point per point of the line.
#[derive(Clone, Copy, Debug)]
pub struct Sweep<'a> {
    /// The phosphor of the line and its bands.
    pub phosphor: Phosphor,
    /// The beam current's modulation, as [`Pen::intensity`].
    pub intensity: f32,
    /// The line.
    pub line: &'a [Pos2],
    /// The inner band's lower and upper edge.
    pub inner: Option<[&'a [Pos2]; 2]>,
    /// The outer band's lower and upper edge, drawn dashed.
    pub outer: Option<[&'a [Pos2]; 2]>,
}

/// The name 0.16.4 gave [`Sweep`], which Eternalist Apps' trace forbids.
#[deprecated(since = "0.16.5", note = "use Sweep; removed in 0.17")]
pub type Trace<'a> = Sweep<'a>;

/// A cathode-ray tube's face in a window of the panel.
#[derive(Clone, Copy, Debug)]
pub struct Tube {
    picture: u64,
}

impl Tube {
    /// A tube whose grain is seeded by `picture`, which should change exactly
    /// when the numbers drawn change.
    pub const fn new(picture: u64) -> Self {
        Self { picture }
    }

    /// Paint the tube over `rect`, letting `write` draw on its face, then the
    /// glass in front of it and the window's edge.
    pub fn show<R>(self, ui: &egui::Ui, rect: Rect, write: impl FnOnce(&mut Screen<'_>) -> R) -> R {
        let painter = ui.painter_at(rect);
        let _shape = painter.rect_filled(rect, 2.0, FACE);
        let pixels_per_point = ui.ctx().pixels_per_point();
        let written = write(&mut Screen {
            whole: painter.clone(),
            painter: painter.clone(),
            style: ui.style(),
            rect,
        });
        glass(&painter, rect, pixels_per_point, self.picture);
        let _shape =
            painter.rect_stroke(rect, 2.0, Stroke::new(1.0, EDGE_STRONG), StrokeKind::Inside);
        written
    }
}

/// The inside of a [`Tube`]'s face, where its beam writes.
pub struct Screen<'a> {
    /// The painter of the whole face, which every confinement narrows afresh.
    whole: Painter,
    painter: Painter,
    style: &'a Style,
    rect: Rect,
}

impl Screen<'_> {
    /// The face's extent.
    pub const fn rect(&self) -> Rect {
        self.rect
    }

    /// Confine further writing to `clip`, within the face.
    pub fn clip(&mut self, clip: Rect) {
        self.painter = self.whole.with_clip_rect(clip.intersect(self.rect));
    }

    /// Lift any confinement set by [`Self::clip`].
    pub fn unclip(&mut self) {
        self.painter = self.whole.clone();
    }

    fn strokes(pen: Pen, mut stroke: impl FnMut(Stroke)) {
        let swell = pen.intensity.max(1.0).sqrt();
        let passes = pen.weight.passes();
        for (index, &(width, alpha)) in passes.iter().enumerate() {
            let core = index + 1 == passes.len();
            let width = if core { width } else { width * swell };
            stroke(Stroke::new(width, pen.colour(alpha)));
        }
    }

    /// An open polyline.
    pub fn line(&mut self, points: &[Pos2], pen: Pen) {
        if points.len() < 2 {
            return;
        }
        Self::strokes(pen, |stroke| {
            let _shape = self.painter.add(Shape::line(points.to_vec(), stroke));
        });
    }

    /// A closed path.
    pub fn ring(&mut self, points: &[Pos2], pen: Pen) {
        if points.len() < 3 {
            return;
        }
        Self::strokes(pen, |stroke| {
            let _shape = self
                .painter
                .add(Shape::closed_line(points.to_vec(), stroke));
        });
    }

    /// An open polyline in dashes of `dash` points with gaps of `gap`.
    pub fn dashed(&mut self, points: &[Pos2], pen: Pen, dash: f32, gap: f32) {
        Self::strokes(pen, |stroke| {
            self.painter
                .extend(Shape::dashed_line(points, stroke, dash, gap));
        });
    }

    /// An ellipse about `centre` with half-axes `radii`.
    pub fn ellipse(&mut self, centre: Pos2, radii: Vec2, pen: Pen) {
        self.ring(&ellipse(centre, radii), pen);
    }

    /// A rectangle with corners rounded to `radius`.
    pub fn rounded(&mut self, rect: Rect, radius: f32, pen: Pen) {
        self.ring(&rounded(rect, radius), pen);
    }

    /// A solid arrowhead whose tip is `tip`, pointing along `along`.
    pub fn arrowhead(&mut self, tip: Pos2, along: Vec2, size: f32, pen: Pen) {
        let along = along.normalized();
        if !along.is_finite() {
            return;
        }
        let back = tip - along * size;
        let across = along.rot90() * (size * 0.42);
        let _shape = self.painter.add(Shape::convex_polygon(
            vec![tip, back + across, back - across],
            pen.colour(pen.weight.alpha()),
            Stroke::NONE,
        ));
    }

    /// A convex region flooded at `density`, from 0 for nothing to 1 for the
    /// full glow of `phosphor`.
    pub fn flood(&mut self, region: Vec<Pos2>, phosphor: Phosphor, density: f32) {
        let _shape = self.painter.add(Shape::convex_polygon(
            region,
            phosphor.lit(255.0 * density),
            Stroke::NONE,
        ));
    }

    /// The band between two edges of equal length, flooded at `density`.
    pub fn band(&mut self, lower: &[Pos2], upper: &[Pos2], phosphor: Phosphor, density: f32) {
        let colour = phosphor.lit(255.0 * density);
        let mut mesh = Mesh::default();
        for (low, high) in lower.iter().zip(upper) {
            mesh.colored_vertex(*low, colour);
            mesh.colored_vertex(*high, colour);
        }
        let pairs = u32::try_from(lower.len().min(upper.len()).saturating_sub(1)).unwrap_or(0);
        for pair in 0..pairs {
            let corner = 2 * pair;
            mesh.add_triangle(corner, corner + 1, corner + 2);
            mesh.add_triangle(corner + 1, corner + 3, corner + 2);
        }
        let _shape = self.painter.add(Shape::mesh(mesh));
    }

    /// A round bead marking one point.
    pub fn bead(&mut self, at: Pos2, phosphor: Phosphor) {
        let _shape = self.painter.circle_filled(at, 3.5, phosphor.ink());
    }

    /// Lay out `text` in the face's lettering at `role`.
    pub fn letter(&self, text: impl Into<String>, role: TypeRole, pen: Pen) -> Arc<Galley> {
        self.painter.layout_no_wrap(
            text.into(),
            role.proportional(self.style),
            pen.colour(pen.weight.alpha()),
        )
    }

    /// Write laid-out lettering with its top left corner at `at`.
    pub fn place(&mut self, at: Pos2, galley: Arc<Galley>) {
        self.painter.galley(at, galley, Color32::PLACEHOLDER);
    }

    /// Write `text` aligned at `at`.
    pub fn write(
        &mut self,
        at: Pos2,
        align: Align2,
        text: impl Into<String>,
        role: TypeRole,
        pen: Pen,
    ) {
        let galley = self.letter(text, role, pen);
        let corner = align.anchor_size(at, galley.size()).min;
        self.place(corner, galley);
    }

    /// A sweep: its outer band, inner band, outer edges dashed, and its line
    /// written bright.
    pub fn sweep(&mut self, sweep: &Sweep<'_>) {
        let lit = sweep.intensity;
        if let Some([low, high]) = sweep.outer {
            self.band(low, high, sweep.phosphor, 16.0 / 255.0 * lit);
        }
        if let Some([low, high]) = sweep.inner {
            self.band(low, high, sweep.phosphor, 30.0 / 255.0 * lit);
        }
        if let Some(edges) = sweep.outer {
            let pen = Pen::new(sweep.phosphor, Weight::Faint).intensity(lit);
            for edge in edges {
                self.dashed(edge, pen, 5.0, 4.0);
            }
        }
        self.line(
            sweep.line,
            Pen::new(sweep.phosphor, Weight::Bright).intensity(lit),
        );
    }

    /// The name 0.16.4 gave [`Self::sweep`].
    #[deprecated(since = "0.16.5", note = "use Screen::sweep; removed in 0.17")]
    pub fn trace(&mut self, sweep: &Sweep<'_>) {
        self.sweep(sweep);
    }

    /// A dashed ruling of the graticule.
    pub fn ruling(&mut self, from: Pos2, to: Pos2) {
        self.dashed(
            &[from, to],
            Pen::new(Phosphor::Ruling, Weight::Faint).intensity(1.25),
            2.0,
            5.0,
        );
    }

    /// The graticule's border round `plot`.
    pub fn border(&mut self, plot: Rect) {
        let _shape = self.painter.rect_stroke(
            plot,
            0.0,
            Stroke::new(1.0, Phosphor::Ruling.lit(210.0)),
            StrokeKind::Inside,
        );
    }

    /// The Reticle's hairline at `x` across `plot`.
    pub fn hairline(&mut self, x: f32, plot: Rect) {
        let _shape = self.painter.line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(1.0, Phosphor::Pale.lit(150.0)),
        );
    }

    /// The Reticle's card beside the hairline at `x`, level with `y` and kept
    /// inside `plot`, with room for `inner` points of reading. Returns the
    /// top left corner of that room.
    pub fn card(&mut self, x: f32, y: f32, plot: Rect, inner: Vec2) -> Pos2 {
        let size = inner + vec2(16.0, 12.0);
        let corner = pos2(
            if x + 14.0 + size.x < plot.right() {
                x + 14.0
            } else {
                x - 14.0 - size.x
            },
            // Not a clamp: a plot shorter than the card keeps the card's top.
            (y - size.y / 2.0)
                .min(plot.bottom() - size.y - 4.0)
                .max(plot.top() + 4.0),
        );
        let card = Rect::from_min_size(corner, size);
        let _shape = self.painter.rect_filled(
            card,
            2.0,
            Color32::from_rgba_unmultiplied(FACE.r(), FACE.g(), FACE.b(), 235),
        );
        let _shape = self.painter.rect_stroke(
            card,
            2.0,
            Stroke::new(1.0, Phosphor::Ruling.lit(200.0)),
            StrokeKind::Inside,
        );
        corner + vec2(8.0, 6.0)
    }
}

/// An alpha from a figure out of 255, held in a byte.
fn byte(alpha: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the alpha is clamped to a byte's range first"
    )]
    let byte = alpha.round().clamp(0.0, 255.0) as u8;
    byte
}

/// Points of an ellipse, enough that no chord is longer than three points.
fn ellipse(centre: Pos2, radii: Vec2) -> Vec<Pos2> {
    let reach = radii.x.max(radii.y).max(1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a vertex count is a small positive whole number"
    )]
    let count = (std::f32::consts::TAU * reach / 3.0)
        .ceil()
        .clamp(16.0, 256.0) as usize;
    #[expect(clippy::cast_precision_loss, reason = "a vertex index is small")]
    let angle = |index: usize| std::f32::consts::TAU * index as f32 / count as f32;
    (0..count)
        .map(|index| {
            let (sin, cos) = angle(index).sin_cos();
            centre + vec2(radii.x * cos, radii.y * sin)
        })
        .collect()
}

/// Points round a rectangle with corners rounded to `radius`, clockwise from
/// the top edge.
fn rounded(rect: Rect, radius: f32) -> Vec<Pos2> {
    let radius = radius
        .min(rect.width() / 2.0)
        .min(rect.height() / 2.0)
        .max(0.0);
    let inner = rect.shrink(radius);
    let corners = [
        (inner.right_top(), -0.25),
        (inner.right_bottom(), 0.0),
        (inner.left_bottom(), 0.25),
        (inner.left_top(), 0.5),
    ];
    let mut points = Vec::with_capacity(4 * 9);
    for (centre, start) in corners {
        for step in 0..=8_u8 {
            let turn = (start + f32::from(step) / 32.0) * std::f32::consts::TAU;
            let (sin, cos) = turn.sin_cos();
            points.push(centre + vec2(cos, sin) * radius);
        }
    }
    points
}

/// A well-mixed word from `seed`: the finaliser of Steele, Lea and Flood's
/// `SplitMix64`.
const fn scatter(seed: u64) -> u64 {
    let mut word = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    word = (word ^ (word >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    word = (word ^ (word >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    word ^ (word >> 31)
}

/// The glass over what the beam wrote: a rim that falls into shadow, a dark
/// line on every third row of device pixels, and a still grain that
/// reshuffles whenever the picture is redrawn from new numbers.
fn glass(painter: &Painter, tube: Rect, pixels_per_point: f32, picture: u64) {
    let mut mesh = Mesh::default();
    let core = tube.shrink(0.3 * tube.width().min(tube.height()));
    for (corners, colour) in [(tube, RIM), (core, Color32::TRANSPARENT)] {
        for corner in [
            corners.left_top(),
            corners.right_top(),
            corners.right_bottom(),
            corners.left_bottom(),
        ] {
            mesh.colored_vertex(corner, colour);
        }
    }
    for side in 0..4 {
        let next = (side + 1) % 4;
        mesh.add_triangle(side, next, 4 + side);
        mesh.add_triangle(next, 4 + next, 4 + side);
    }

    let pixel = pixels_per_point.recip();
    let pitch = (3.0 * pixels_per_point).round().max(3.0) * pixel;
    let thickness = pixels_per_point.round().max(1.0) * pixel;
    let mut row = (tube.top() * pixels_per_point).ceil() * pixel;
    while row + thickness <= tube.bottom() {
        mesh.add_colored_rect(
            Rect::from_min_max(pos2(tube.left(), row), pos2(tube.right(), row + thickness)),
            SCANLINE,
        );
        row += pitch;
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a fleck count is a small positive whole number"
    )]
    let flecks = (tube.area() / GRAIN_SPARSITY).min(GRAIN_MOST) as u64;
    for fleck in 0..flecks {
        let word = scatter(picture.wrapping_mul(0x0001_0000_0001).wrapping_add(fleck));
        #[expect(
            clippy::cast_possible_truncation,
            reason = "each sixteen bits of the word is taken as one fraction"
        )]
        let [across, down, glow] =
            [0, 16, 32].map(|shift| f32::from((word >> shift) as u16) / 65_536.0);
        mesh.add_colored_rect(
            Rect::from_min_size(
                pos2(
                    tube.left() + across * tube.width(),
                    tube.top() + down * tube.height(),
                ),
                vec2(thickness, thickness),
            ),
            GRAIN.gamma_multiply(0.03 + 0.11 * glow),
        );
    }
    let _shape = painter.add(Shape::mesh(mesh));
}
