//! The common Poolrooms foundry: one illuminant, one bronze charge, one set of
//! dies. Screen coordinates lie in the x-y plane with +y downward; the viewer
//! lies on +z. The distant key is confined to the y-z plane at 60° above the
//! top-of-screen horizon, so L=(0, -½, √3/2). Every authored metal part is cut
//! from these responses rather than carrying a private imitation.

use std::{f32::consts::FRAC_1_SQRT_2, sync::Arc};

use egui::{Color32, Galley, Mesh, Pos2, Rect, Shape, Stroke, Vec2, epaint::Vertex};

use super::mechanism::CouplingPort;
pub(super) mod law;
#[cfg(feature = "foundry-atelier")]
pub(super) mod optics;

pub(crate) use law::RIM_WIDTH;
use law::*;

pub(crate) const ABYSS: Color32 = Color32::from_rgb(3, 3, 4);
pub(crate) const CONTROL_STOCK_DIAMETER: f32 = 14.0;
pub(crate) const RIM_RADIUS: f32 = 1.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SootKeyline {
    eighth_pixels: u8,
    srgb: u8,
}

impl SootKeyline {
    pub(crate) const PRODUCTION: Self = Self::new(8, 0);

    pub(crate) const fn new(eighth_pixels: u8, srgb: u8) -> Self {
        assert!(eighth_pixels > 0, "a soot keyline must expose material");
        Self {
            eighth_pixels,
            srgb,
        }
    }

    pub(crate) const fn width_pixels(self) -> f32 {
        self.eighth_pixels as f32 / 8.0
    }

    #[cfg(feature = "foundry-atelier")]
    pub(crate) const fn srgb(self) -> u8 {
        self.srgb
    }

    const fn color(self) -> Color32 {
        Color32::from_gray(self.srgb)
    }

    #[cfg(feature = "foundry-atelier")]
    const fn scaled(self, numerator: u8, denominator: u8) -> Self {
        Self::new(
            self.eighth_pixels
                .saturating_mul(numerator)
                .div_ceil(denominator),
            self.srgb,
        )
    }
}

#[cfg(feature = "foundry-atelier")]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum DieTopology {
    #[default]
    Production,
    Keyline,
    FlatBottom,
    ShadowWall,
    Radiused,
    Hybrid,
    Inlay,
    Raised,
    Washed,
}

#[cfg(feature = "foundry-atelier")]
impl DieTopology {
    pub(crate) const ALL: [Self; 9] = [
        Self::Production,
        Self::Keyline,
        Self::FlatBottom,
        Self::ShadowWall,
        Self::Radiused,
        Self::Hybrid,
        Self::Inlay,
        Self::Raised,
        Self::Washed,
    ];

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Production => "PRODUCTION",
            Self::Keyline => "FULL PERIMETER",
            Self::FlatBottom => "FLAT-BOTTOM STAMP",
            Self::ShadowWall => "SHADOW-WALL DEPOSITION",
            Self::Radiused => "RADIUSED PUNCH",
            Self::Hybrid => "FINISH-SENSITIVE HYBRID",
            Self::Inlay => "SHALLOW FLUSH INLAY",
            Self::Raised => "RAISED PUNCH CAMEO",
            Self::Washed => "OXIDE-WASHED BOWL",
        }
    }

    pub(crate) const fn register(self) -> &'static str {
        match self {
            Self::Production => "current square-offset composite",
            Self::Keyline => "full soot perimeter · no relief",
            Self::FlatBottom => "steep bronze wall · sooted floor toe",
            Self::ShadowWall => "soot confined to the key-occluded wall",
            Self::Radiused => "mark sunk by a proportional punch · oxide lodged in the recess",
            Self::Hybrid => {
                "bare and void marks sunk · enamels screened into a field round a proud mark"
            }
            Self::Inlay => "near-flush fill · narrow contact occlusion",
            Self::Raised => {
                "mark left proud in a punched field · rough floor takes oxide or screen"
            }
            Self::Washed => "radiused strike · broken oxide deposition",
        }
    }
}

#[cfg(feature = "foundry-atelier")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct StudyEtchPalette {
    pub(crate) surface: Color32,
    pub(crate) key_wall: Color32,
    pub(crate) lee_wall: Color32,
    pub(crate) flank: Color32,
}

#[cfg(feature = "foundry-atelier")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct StudyEtch {
    pub(crate) topology: DieTopology,
    pub(crate) palette: StudyEtchPalette,
    pub(crate) keyline: SootKeyline,
    /// The brass the mark is struck into.
    pub(crate) stock: optics::Candidate,
}

#[cfg(feature = "foundry-atelier")]
impl StudyEtch {
    pub(crate) const fn new(
        topology: DieTopology,
        palette: StudyEtchPalette,
        eighth_pixels: u8,
        srgb: u8,
        stock: optics::Candidate,
    ) -> Self {
        Self {
            topology,
            palette,
            keyline: SootKeyline::new(eighth_pixels, srgb),
            stock,
        }
    }
}

#[cfg(feature = "foundry-atelier")]
#[derive(Clone, Copy)]
pub(crate) enum StudyFloor {
    Bright,
    Void,
    Danger(u32),
    Love(u32),
}

const STAMP_GAUGE: f32 = 1.0;
const PLAQUE_RISE: f32 = 2.0;
const PLAQUE_BEVEL_RUN: f32 = PLAQUE_RISE;
const PLAQUE_TEXT_PAD_X: f32 = 6.0;
const PLAQUE_ETCH_DEPTH: f32 = 0.96;
const PLAQUE_ETCH_BEVEL_RUN: f32 = 0.42;
const FLAT_CUT_BEVEL_RUN: f32 = 0.42;
const PAINT_GRAIN_PITCH: f32 = 1.6;
pub(super) const DANGER_PAINT: Color32 = Color32::from_rgb(212, 74, 40);
pub(super) const LOVE_PAINT: Color32 = Color32::from_rgb(191, 61, 105);
const _: () =
    assert!(PLAQUE_ETCH_DEPTH < PLAQUE_RISE && PLAQUE_ETCH_DEPTH / PLAQUE_ETCH_BEVEL_RUN > 2.0);
const COUPLING_TIE_DIAMETER: f32 = 1.55;
const COUPLING_TIE_BURIAL: f32 = 0.7;

#[derive(Clone, Copy)]
pub(crate) enum StockAxis {
    ScreenX,
    ScreenY,
}

/// Diffuse and Blinn-Phong response from the y and z components of a unit
/// normal. The omitted x component is immaterial because the illuminant and
/// half-vector both lie in the y-z plane.
pub(crate) fn yz_lumen(ny: f32, nz: f32, shine: f32) -> (f32, f32) {
    let diffuse = (ny * LIGHT_Y + nz * LIGHT_Z).max(0.0);
    let specular = (ny * HALF_Y + nz * HALF_Z).max(0.0).powf(shine);
    (diffuse, specular)
}

/// The foundry's oxidized-bronze ramp. `tone` is illumination, not a new
/// material choice: shadow, body, and polished glint are fixed alloy swatches.
pub(crate) fn bronze(tone: f32) -> Color32 {
    let [r, g, b] = bronze_rgb(tone);
    Color32::from_rgb(r, g, b)
}

/// Bronze cut on a lathe, evaluated under the foundry illuminant. `ny` and
/// `nz` are the visible surface normal's components in the common universe.
pub(crate) fn turned_bronze(ny: f32, nz: f32) -> Color32 {
    let (diffuse, specular) = yz_lumen(ny, nz, METAL_SHINE);
    bronze(0.16 + 0.5 * diffuse + 0.8 * specular)
}

/// Freshly exposed tool-cut bronze under the foundry illuminant.
///
/// The stronger diffuse and specular charge is an exposure compression for
/// subpixel cut walls: it preserves their alloy hue and directional light while
/// keeping a narrow incision legible against darkened stock.
fn fresh_cut_bronze(ny: f32, nz: f32) -> Color32 {
    let (diffuse, specular) = yz_lumen(ny, nz, METAL_SHINE);
    bronze(0.24 + 0.68 * diffuse + specular)
}

#[derive(Clone, Copy)]
pub(crate) enum EngravingFloor {
    Void,
    Danger(u32),
    Love(u32),
}

/// Perspective magnification at a faceplate-normal elevation in the common
/// fixed camera. Dynamic glyph masks use this same projection as baked solids.
pub(crate) fn perspective_scale(z: f32) -> f32 {
    EYE_Z / (EYE_Z - z).max(1.0)
}

fn project([x, y, z]: [f32; 3]) -> Vec2 {
    Vec2::new(x, y) * perspective_scale(z)
}

pub(crate) fn darkened_bronze(position: [f32; 3], normal: [f32; 3]) -> Color32 {
    let [r, g, b] = darkened_bronze_rgb(darkened_metal_tone(position, normal));
    Color32::from_rgb(r, g, b)
}

/// Engrave a dynamic plaque glyph with a steep, flat-bottomed cutter.
///
/// The exposed key-facing wall advances by a raster-legible but steep bevel
/// run. The nominal glyph then forms the soot-black floor: the cutter changes
/// the incision's relief without emboldening its letterform.
fn plaque_engraving(
    painter: &egui::Painter,
    clip: Rect,
    pos: Pos2,
    galley: Arc<Galley>,
    surface_z: f32,
    depth: f32,
) {
    let incision = painter.with_clip_rect(clip);
    let wall_run = PLAQUE_ETCH_BEVEL_RUN * perspective_scale(surface_z);
    let normalizer = depth.hypot(PLAQUE_ETCH_BEVEL_RUN);
    incision.galley_with_override_text_color(
        pos + Vec2::new(0.0, wall_run),
        galley.clone(),
        fresh_cut_bronze(-depth / normalizer, PLAQUE_ETCH_BEVEL_RUN / normalizer),
    );
    incision.galley_with_override_text_color(pos, galley, Color32::BLACK);
}

/// A freshly exposed V-cut whose key-facing wall is the dominant glyph face.
///
/// Identification plaques use a steeper, soot-black cut through
/// [`plaque_engraving`].
/// Action glyphs reverse the visible-wall ordering: the same recessed floor
/// remains along the up-screen lip, while the illuminated bronze wall occupies
/// most of the cut. One physical pixel of that floor remains exposed around the
/// wall as its keyline. Every pass still derives from the groove depth and fixed
/// light rather than an ornamental text outline.
pub(crate) fn bright_cut_etch(
    painter: &egui::Painter,
    clip: Rect,
    pos: Pos2,
    galley: Arc<Galley>,
    surface_z: f32,
    depth: f32,
    exposure: f32,
    keyline: SootKeyline,
) {
    let incision = painter.with_clip_rect(clip);
    let light_fall = depth * (-LIGHT_Y / LIGHT_Z) * perspective_scale(surface_z);
    let wall = pos + Vec2::new(0.0, light_fall);
    paint_soot_keyline(&incision, wall, &galley, keyline);
    incision.galley_with_override_text_color(
        pos - Vec2::new(0.0, light_fall * 0.20),
        galley.clone(),
        bronze(0.07).gamma_multiply(exposure),
    );
    incision.galley_with_override_text_color(
        wall,
        galley,
        fresh_cut_bronze(-FRAC_1_SQRT_2, FRAC_1_SQRT_2).gamma_multiply(exposure),
    );
}

/// A steep engraving with a narrow bronze wall and a flat material floor.
///
/// The relief is derived from the same dynamic glyph mask as the floor, so it
/// remains available to every scalar admitted by the font chain. Every painted
/// floor exposes one physical pixel of soot-black primer around its edge.
pub(crate) fn flat_cut_etch(
    painter: &egui::Painter,
    clip: Rect,
    pos: Pos2,
    galley: Arc<Galley>,
    surface_z: f32,
    depth: f32,
    floor: EngravingFloor,
    exposure: f32,
    keyline: SootKeyline,
) {
    let incision = painter.with_clip_rect(clip);
    let wall_run = FLAT_CUT_BEVEL_RUN * perspective_scale(surface_z);
    let normalizer = depth.hypot(FLAT_CUT_BEVEL_RUN);
    incision.galley_with_override_text_color(
        pos - Vec2::new(0.0, wall_run * 0.18),
        galley.clone(),
        bronze(0.04).gamma_multiply(exposure),
    );
    incision.galley_with_override_text_color(
        pos + Vec2::new(0.0, wall_run),
        galley.clone(),
        fresh_cut_bronze(-depth / normalizer, FLAT_CUT_BEVEL_RUN / normalizer)
            .gamma_multiply(exposure),
    );
    let (albedo, seed) = match floor {
        EngravingFloor::Void => {
            incision.galley_with_override_text_color(pos, galley, Color32::BLACK);
            return;
        }
        EngravingFloor::Danger(seed) => (DANGER_PAINT, seed),
        EngravingFloor::Love(seed) => (LOVE_PAINT, seed),
    };
    let paint = albedo.gamma_multiply(exposure);
    paint_soot_keyline(&incision, pos, &galley, keyline);
    let _floor = incision.add(Shape::galley(
        pos,
        painted_galley(galley, paint, seed),
        rough_paint(paint, seed, 0, 0),
    ));
}

#[cfg(feature = "foundry-atelier")]
pub(crate) fn study_etch(
    painter: &egui::Painter,
    clip: Rect,
    pos: Pos2,
    galley: Arc<Galley>,
    treatment: StudyEtch,
    floor: StudyFloor,
) {
    let incision = painter.with_clip_rect(clip);
    let pixel = 1.0 / painter.pixels_per_point();
    if treatment.topology == DieTopology::Production {
        let wall = 0.42 * pixel;
        match floor {
            StudyFloor::Bright => {
                let face = pos + Vec2::new(0.0, wall);
                paint_soot_keyline(&incision, face, &galley, treatment.keyline);
                incision.galley_with_override_text_color(
                    pos - Vec2::new(0.0, wall * 0.2),
                    galley.clone(),
                    treatment.palette.lee_wall,
                );
                paint_study_floor(&incision, face, galley, floor, treatment.palette.key_wall);
            }
            StudyFloor::Void | StudyFloor::Danger(_) | StudyFloor::Love(_) => {
                incision.galley_with_override_text_color(
                    pos - Vec2::new(0.0, wall * 0.18),
                    galley.clone(),
                    treatment.palette.lee_wall,
                );
                incision.galley_with_override_text_color(
                    pos + Vec2::new(0.0, wall),
                    galley.clone(),
                    treatment.palette.key_wall,
                );
                if !matches!(floor, StudyFloor::Void) {
                    paint_soot_keyline(&incision, pos, &galley, treatment.keyline);
                }
                paint_study_floor(&incision, pos, galley, floor, treatment.palette.surface);
            }
        }
        return;
    }

    let wall = match treatment.topology {
        DieTopology::Production
        | DieTopology::Keyline
        | DieTopology::Inlay
        | DieTopology::Radiused
        | DieTopology::Hybrid
        | DieTopology::Raised => 0.0,
        DieTopology::FlatBottom | DieTopology::ShadowWall => 0.62,
        DieTopology::Washed => 0.78,
    } * pixel;

    match treatment.topology {
        DieTopology::Production => unreachable!("production returns before prototype dispatch"),
        DieTopology::Radiused | DieTopology::Hybrid | DieTopology::Raised => {
            unreachable!("struck as relief before any stencil is laid")
        }
        DieTopology::Keyline => {
            paint_soot_keyline(&incision, pos, &galley, treatment.keyline);
            paint_study_floor(&incision, pos, galley, floor, treatment.palette.surface);
        }
        DieTopology::FlatBottom => {
            incision.galley_with_override_text_color(
                pos - Vec2::new(0.0, wall * 0.28),
                galley.clone(),
                treatment.palette.lee_wall,
            );
            incision.galley_with_override_text_color(
                pos + Vec2::new(0.0, wall),
                galley.clone(),
                treatment.palette.key_wall,
            );
            paint_soot_keyline(&incision, pos, &galley, treatment.keyline.scaled(2, 3));
            paint_study_floor(&incision, pos, galley, floor, treatment.palette.surface);
        }
        DieTopology::ShadowWall => {
            incision.galley_with_override_text_color(
                pos + Vec2::new(0.0, treatment.keyline.width_pixels() * pixel),
                galley.clone(),
                treatment.keyline.color(),
            );
            incision.galley_with_override_text_color(
                pos - Vec2::new(0.0, wall * 0.24),
                galley.clone(),
                treatment.palette.lee_wall,
            );
            incision.galley_with_override_text_color(
                pos + Vec2::new(0.0, wall * 0.66),
                galley.clone(),
                treatment.palette.key_wall,
            );
            paint_study_floor(&incision, pos, galley, floor, treatment.palette.surface);
        }
        DieTopology::Inlay => {
            paint_soot_keyline(&incision, pos, &galley, treatment.keyline.scaled(1, 3));
            paint_study_floor(&incision, pos, galley, floor, treatment.palette.flank);
        }
        DieTopology::Washed => {
            paint_radiused_wall(&incision, pos, &galley, wall, treatment.palette);
            for (step, alpha) in [(0.45, 0.78), (0.72, 0.46), (1.0, 0.24)] {
                incision.galley_with_override_text_color(
                    pos + Vec2::new(wall * step * 0.32, wall * step),
                    galley.clone(),
                    treatment.keyline.color().gamma_multiply(alpha),
                );
            }
            paint_study_floor(&incision, pos, galley, floor, treatment.palette.flank);
        }
    }
}

#[cfg(feature = "foundry-atelier")]
fn paint_radiused_wall(
    painter: &egui::Painter,
    pos: Pos2,
    galley: &Arc<Galley>,
    run: f32,
    palette: StudyEtchPalette,
) {
    for (offset, color) in [
        (Vec2::new(0.0, -run), palette.lee_wall),
        (Vec2::new(-run * 0.64, -run * 0.42), palette.flank),
        (Vec2::new(run * 0.64, run * 0.42), palette.flank),
        (Vec2::new(0.0, run), palette.key_wall),
    ] {
        painter.galley_with_override_text_color(pos + offset, galley.clone(), color);
    }
}

#[cfg(feature = "foundry-atelier")]
fn paint_study_floor(
    painter: &egui::Painter,
    pos: Pos2,
    galley: Arc<Galley>,
    floor: StudyFloor,
    bright: Color32,
) {
    let (albedo, seed) = match floor {
        StudyFloor::Bright => {
            painter.galley_with_override_text_color(pos, galley, bright);
            return;
        }
        StudyFloor::Void => {
            painter.galley_with_override_text_color(pos, galley, Color32::BLACK);
            return;
        }
        StudyFloor::Danger(seed) => (DANGER_PAINT, seed),
        StudyFloor::Love(seed) => (LOVE_PAINT, seed),
    };
    let _floor = painter.add(Shape::galley(
        pos,
        painted_galley(galley, albedo, seed),
        rough_paint(albedo, seed, 0, 0),
    ));
}

fn paint_soot_keyline(
    painter: &egui::Painter,
    pos: Pos2,
    galley: &Arc<Galley>,
    keyline: SootKeyline,
) {
    let run = keyline.width_pixels() / painter.pixels_per_point();
    for [x, y] in [
        [-1.0, -1.0],
        [0.0, -1.0],
        [1.0, -1.0],
        [-1.0, 0.0],
        [1.0, 0.0],
        [-1.0, 1.0],
        [0.0, 1.0],
        [1.0, 1.0],
    ] {
        painter.galley_with_override_text_color(
            pos + Vec2::new(x * run, y * run),
            galley.clone(),
            keyline.color(),
        );
    }
}

fn painted_galley(mut galley: Arc<Galley>, albedo: Color32, seed: u32) -> Arc<Galley> {
    let galley_mut = Arc::make_mut(&mut galley);
    galley_mut.mesh_bounds = Rect::NOTHING;
    galley_mut.num_vertices = 0;
    galley_mut.num_indices = 0;

    for (row_index, placed_row) in galley_mut.rows.iter_mut().enumerate() {
        let row = Arc::make_mut(&mut placed_row.row);
        let source = &row.visuals.mesh;
        let glyph_vertices = &source.vertices[row.visuals.glyph_vertex_range.clone()];
        let mut painted = Mesh::with_texture(source.texture_id);

        if glyph_vertices.len() % 4 == 0 {
            for (glyph_index, quad) in glyph_vertices.as_chunks::<4>().0.iter().enumerate() {
                subdivide_painted_quad(
                    &mut painted,
                    quad,
                    albedo,
                    seed ^ (row_index as u32).wrapping_mul(0x9e37_79b9)
                        ^ (glyph_index as u32).wrapping_mul(0x85eb_ca6b),
                );
            }
        } else {
            painted = source.clone();
            for (index, vertex) in painted.vertices.iter_mut().enumerate() {
                vertex.color = rough_paint(albedo, seed, index, 0);
            }
        }

        row.visuals.mesh = painted;
        row.visuals.mesh_bounds = row.visuals.mesh.calc_bounds();
        row.visuals.glyph_index_start = 0;
        row.visuals.glyph_vertex_range = 0..row.visuals.mesh.vertices.len();
        galley_mut.mesh_bounds |= row.visuals.mesh_bounds.translate(placed_row.pos.to_vec2());
        galley_mut.num_vertices += row.visuals.mesh.vertices.len();
        galley_mut.num_indices += row.visuals.mesh.indices.len();
    }
    galley
}

fn subdivide_painted_quad(mesh: &mut Mesh, quad: &[Vertex], albedo: Color32, seed: u32) {
    let [top_left, top_right, bottom_left, _bottom_right] = quad else {
        unreachable!("glyph meshes are partitioned into four-vertex quads");
    };
    let width = top_left.pos.distance(top_right.pos);
    let height = top_left.pos.distance(bottom_left.pos);
    let columns = (width / PAINT_GRAIN_PITCH).ceil().clamp(1.0, 12.0) as usize;
    let rows = (height / PAINT_GRAIN_PITCH).ceil().clamp(1.0, 12.0) as usize;
    let base = mesh.vertices.len() as u32;

    for y in 0..=rows {
        let fy = y as f32 / rows as f32;
        for x in 0..=columns {
            let fx = x as f32 / columns as f32;
            mesh.vertices.push(Vertex {
                pos: Pos2::new(
                    egui::lerp(top_left.pos.x..=top_right.pos.x, fx),
                    egui::lerp(top_left.pos.y..=bottom_left.pos.y, fy),
                ),
                uv: Pos2::new(
                    egui::lerp(top_left.uv.x..=top_right.uv.x, fx),
                    egui::lerp(top_left.uv.y..=bottom_left.uv.y, fy),
                ),
                color: rough_paint(albedo, seed, x, y),
            });
        }
    }
    for y in 0..rows {
        for x in 0..columns {
            let stride = columns + 1;
            let top_left = base + (y * stride + x) as u32;
            let top_right = top_left + 1;
            let bottom_left = top_left + stride as u32;
            let bottom_right = bottom_left + 1;
            mesh.indices.extend_from_slice(&[
                top_left,
                top_right,
                bottom_left,
                bottom_left,
                top_right,
                bottom_right,
            ]);
        }
    }
}

fn rough_paint(albedo: Color32, seed: u32, x: usize, y: usize) -> Color32 {
    let mut grain =
        seed ^ (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    grain ^= grain >> 16;
    grain = grain.wrapping_mul(0x7feb_352d);
    grain ^= grain >> 15;
    let light = (grain & 0x1f) as i16 - 15;
    let [r, g, b, _] = albedo.to_array();
    Color32::from_rgb(
        (i16::from(r) + light).clamp(0, 255) as u8,
        (i16::from(g) + light / 2).clamp(0, 255) as u8,
        (i16::from(b) + light / 4).clamp(0, 255) as u8,
    )
}

/// A casing-height bronze identification plate with a dynamically etched face.
/// Its 2 pt rise and 2 pt run form literal 45° edge facets; runtime varies only
/// the extrusion's width and its text mask.
pub(crate) struct Plaque {
    galley: Arc<Galley>,
    face_size: Vec2,
    footprint: Vec2,
}

impl Plaque {
    pub(crate) fn new(galley: Arc<Galley>, height: f32) -> Self {
        assert!(
            height > 2.0 * PLAQUE_BEVEL_RUN,
            "a plaque must admit its two bevels"
        );
        let face_h = height - 2.0 * PLAQUE_BEVEL_RUN;
        let floor_scale = perspective_scale(PLAQUE_RISE - PLAQUE_ETCH_DEPTH);
        let face_size = Vec2::new(
            galley.size().x / floor_scale + 2.0 * PLAQUE_TEXT_PAD_X,
            face_h,
        );
        let base_size = face_size + Vec2::splat(2.0 * PLAQUE_BEVEL_RUN);
        let crown_size = face_size * perspective_scale(PLAQUE_RISE);
        Self {
            galley,
            face_size,
            footprint: Vec2::new(base_size.x.max(crown_size.x), height),
        }
    }

    pub(crate) const fn size(&self) -> Vec2 {
        self.footprint
    }

    pub(crate) fn paint(&self, painter: &egui::Painter, center: Pos2) {
        let crown = raised_sheet(
            painter,
            center,
            self.face_size,
            PLAQUE_RISE,
            PLAQUE_BEVEL_RUN,
        );
        plaque_engraving(
            painter,
            crown,
            crown.center()
                - super::typography::ink_bounds(&self.galley)
                    .center()
                    .to_vec2(),
            self.galley.clone(),
            PLAQUE_RISE,
            PLAQUE_ETCH_DEPTH,
        );
    }
}

/// Raise a variable rectangular face from the common work-darkened sheet.
///
/// The returned rectangle is the projected crown. `face_size`, `rise`, and
/// `bevel_run` remain physical foundry dimensions; every facet is illuminated
/// from its actual three-dimensional normal.
pub(crate) fn raised_sheet(
    painter: &egui::Painter,
    center: Pos2,
    face_size: Vec2,
    rise: f32,
    bevel_run: f32,
) -> Rect {
    raised_sheet_with_reflection_contrast(painter, center, face_size, rise, bevel_run, 1.0)
}

/// Raise a variable-length scroll nut whose reflection remains legible at
/// every content ratio.
///
/// The nut's geometry and finite-eye sampling remain literal. Only reflection
/// contrast is pulled toward one stock gauge, preventing long nuts from
/// becoming a glare study and short nuts from collapsing to a flat swatch.
pub(crate) fn raised_scroll_nut(
    painter: &egui::Painter,
    center: Pos2,
    face_size: Vec2,
    rise: f32,
    bevel_run: f32,
) -> Rect {
    const REFLECTION_EQUIPOISE: f32 = 144.0;
    const REFLECTION_CONTRAST_MIN: f32 = 0.70;
    const REFLECTION_CONTRAST_MAX: f32 = 1.20;
    let reflection_contrast = (REFLECTION_EQUIPOISE / face_size.y)
        .sqrt()
        .clamp(REFLECTION_CONTRAST_MIN, REFLECTION_CONTRAST_MAX);
    raised_sheet_with_reflection_contrast(
        painter,
        center,
        face_size,
        rise,
        bevel_run,
        reflection_contrast,
    )
}

fn raised_sheet_with_reflection_contrast(
    painter: &egui::Painter,
    center: Pos2,
    face_size: Vec2,
    rise: f32,
    bevel_run: f32,
    reflection_contrast: f32,
) -> Rect {
    assert!(
        face_size.min_elem() > 0.0 && rise > 0.0 && bevel_run > 0.0,
        "raised sheet dimensions must be positive"
    );
    assert!(
        reflection_contrast > 0.0,
        "reflection contrast must be positive"
    );
    let base_size = face_size + Vec2::splat(2.0 * bevel_run);
    let base = Rect::from_center_size(center, base_size);
    let crown = Rect::from_center_size(center, face_size * perspective_scale(rise));
    let shadow = Rect::from_center_size(
        center + Vec2::new(0.0, -LIGHT_Y / LIGHT_Z * rise),
        face_size,
    );
    let _shadow = painter.rect_filled(shadow, 0.0, Color32::from_black_alpha(64));

    let [btl, btr, bbr, bbl] = [
        [-base_size.x * 0.5, -base_size.y * 0.5, 0.0],
        [base_size.x * 0.5, -base_size.y * 0.5, 0.0],
        [base_size.x * 0.5, base_size.y * 0.5, 0.0],
        [-base_size.x * 0.5, base_size.y * 0.5, 0.0],
    ];
    let [ctl, ctr, cbr, cbl] = [
        [-face_size.x * 0.5, -face_size.y * 0.5, rise],
        [face_size.x * 0.5, -face_size.y * 0.5, rise],
        [face_size.x * 0.5, face_size.y * 0.5, rise],
        [-face_size.x * 0.5, face_size.y * 0.5, rise],
    ];
    let columns = (face_size.x / DARK_REFLECTION_CELL).ceil() as usize;
    let rows = (face_size.y / DARK_REFLECTION_CELL).ceil() as usize;
    let mut metal = Mesh::default();
    metal.vertices.reserve(16 + 4 * columns * rows);
    metal.indices.reserve(24 + 6 * columns * rows);
    let mut facet = |corners: [[f32; 3]; 4], normal| {
        let base = metal.vertices.len() as u32;
        for corner in corners {
            let anchor = [corner[0], 0.0, corner[2]];
            let anchor_tone = darkened_metal_tone(anchor, normal);
            let reflected_tone = darkened_metal_tone(corner, normal);
            let tone = anchor_tone + reflection_contrast * (reflected_tone - anchor_tone);
            let [r, g, b] = darkened_bronze_rgb(tone);
            metal.colored_vertex(center + project(corner), Color32::from_rgb(r, g, b));
        }
        metal.add_triangle(base, base + 1, base + 2);
        metal.add_triangle(base, base + 2, base + 3);
    };
    facet([btl, btr, ctr, ctl], [0.0, -rise, bevel_run]);
    facet([btr, bbr, cbr, ctr], [rise, 0.0, bevel_run]);
    facet([bbr, bbl, cbl, cbr], [0.0, rise, bevel_run]);
    facet([bbl, btl, ctl, cbl], [-rise, 0.0, bevel_run]);
    let point = |x: usize, y: usize| {
        [
            -face_size.x * 0.5 + face_size.x * x as f32 / columns as f32,
            -face_size.y * 0.5 + face_size.y * y as f32 / rows as f32,
            rise,
        ]
    };
    for y in 0..rows {
        for x in 0..columns {
            facet(
                [
                    point(x, y),
                    point(x + 1, y),
                    point(x + 1, y + 1),
                    point(x, y + 1),
                ],
                [0.0, 0.0, 1.0],
            );
        }
    }
    let _metal = painter.add(Shape::mesh(metal));
    let _silhouette = painter.rect_stroke(
        base,
        0.0,
        Stroke::new(0.7_f32, bronze(0.10)),
        egui::StrokeKind::Inside,
    );
    crown
}

/// A variable-span sheet cut from work-darkened bronze.
///
/// Dynamic numerical registers vary only in x-span, so their casing face
/// remains one planar surface in the common universe. Cells merely sample the
/// finite-eye reflection law densely enough for egui's color interpolation;
/// they do not counterfeit relief.
pub(crate) fn darkened_sheet(painter: &egui::Painter, rect: Rect) {
    let columns = (rect.width() / DARK_REFLECTION_CELL).ceil() as usize;
    let rows = (rect.height() / DARK_REFLECTION_CELL).ceil() as usize;
    let point = |x: usize, y: usize| {
        [
            -rect.width() * 0.5 + rect.width() * x as f32 / columns as f32,
            -rect.height() * 0.5 + rect.height() * y as f32 / rows as f32,
            0.0,
        ]
    };
    let mut mesh = Mesh::default();
    mesh.vertices.reserve(4 * columns * rows);
    mesh.indices.reserve(6 * columns * rows);
    for y in 0..rows {
        for x in 0..columns {
            let base = mesh.vertices.len() as u32;
            for p in [
                point(x, y),
                point(x + 1, y),
                point(x + 1, y + 1),
                point(x, y + 1),
            ] {
                mesh.colored_vertex(
                    rect.center() + project(p),
                    darkened_bronze(p, [0.0, 0.0, 1.0]),
                );
            }
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base, base + 2, base + 3);
        }
    }
    let _face = painter.add(Shape::mesh(mesh));
    let _edge = painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(0.7_f32, bronze(0.10)),
        egui::StrokeKind::Inside,
    );
}

/// Forge the two rods joining adjacent physical attachment ports. Their ends
/// bury into both casings, so no counterfeit end caps remain visible.
pub(crate) fn tie_pair(left: CouplingPort, right: CouplingPort) -> Shape {
    assert!(
        left.anchors[0].x < right.anchors[0].x,
        "coupling ports must advance left-to-right"
    );
    Shape::Vec(
        left.anchors
            .into_iter()
            .zip(right.anchors)
            .map(|(left, right)| {
                let axis = (right - left).normalized();
                cylinder_between(
                    left - axis * COUPLING_TIE_BURIAL,
                    right + axis * COUPLING_TIE_BURIAL,
                    COUPLING_TIE_DIAMETER,
                )
            })
            .collect(),
    )
}

/// Replay an already projected and illuminated 2D foundry artifact.
pub(crate) fn paint_compiled(painter: &egui::Painter, clip: Rect, mesh: &Arc<Mesh>) {
    let _shape = painter.with_clip_rect(clip).add(Shape::mesh(mesh.clone()));
}

/// Orthographic cylindrical stock with a strictly untapered silhouette. A
/// screen-x roller and a screen-y handle share the same circular section; only
/// the section's orientation against the global light differs.
pub(crate) fn cylinder(painter: &egui::Painter, rect: Rect, axis: StockAxis) {
    let (start, end, diameter) = match axis {
        StockAxis::ScreenX => (
            Pos2::new(rect.left(), rect.center().y),
            Pos2::new(rect.right(), rect.center().y),
            rect.height(),
        ),
        StockAxis::ScreenY => (
            Pos2::new(rect.center().x, rect.top()),
            Pos2::new(rect.center().x, rect.bottom()),
            rect.width(),
        ),
    };
    let _stock = painter.add(cylinder_between(start, end, diameter));
}

fn cylinder_between(start: Pos2, end: Pos2, diameter: f32) -> Shape {
    const BANDS: usize = 14;
    let axis = (end - start).normalized();
    let wing = Vec2::new(-axis.y, axis.x);
    let radius = diameter * 0.5;
    let mut mesh = Mesh::default();
    for band in 0..=BANDS {
        let f = band as f32 / BANDS as f32;
        let s = f * 2.0 - 1.0;
        let nz = (1.0 - s * s).max(0.0).sqrt();
        let ny = wing.y * s;
        let color = turned_bronze(ny, nz);
        let offset = wing * (s * radius);
        mesh.colored_vertex(start + offset, color);
        mesh.colored_vertex(end + offset, color);
        if band > 0 {
            let base = (band as u32 - 1) * 2;
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base + 1, base + 3, base + 2);
        }
    }
    let edge = Stroke::new(0.7_f32, bronze(0.12));
    Shape::Vec(vec![
        Shape::mesh(mesh),
        Shape::line_segment([start - wing * radius, end - wing * radius], edge),
        Shape::line_segment([start + wing * radius, end + wing * radius], edge),
    ])
}

/// Project a triangular ridge whose two visible strips are its actual planar
/// facets. Line tessellation supplies coverage antialiasing after projection;
/// color still comes from each facet's three-dimensional normal.
pub(crate) fn triangular_ridge(painter: &egui::Painter, segment: [Pos2; 2], width: f32, rise: f32) {
    assert!(width > 0.0 && rise > 0.0, "ridge stock must be positive");
    let axis = (segment[1] - segment[0]).normalized();
    let wing = Vec2::new(-axis.y, axis.x);
    let keyward = if wing.y <= 0.0 { wing } else { -wing };
    let run = width * 0.5;
    let normalizer = (run * run + rise * rise).sqrt();
    let normal = |side: f32| {
        [
            keyward.x * rise * side / normalizer,
            keyward.y * rise * side / normalizer,
            run / normalizer,
        ]
    };
    let facet = |side: f32| {
        let offset = keyward * (side * width * 0.25);
        Shape::line_segment(
            [segment[0] + offset, segment[1] + offset],
            Stroke::new(
                width * 0.5,
                darkened_bronze([0.0, 0.0, rise * 0.5], normal(side)),
            ),
        )
    };
    let _ridge = painter.add(Shape::Vec(vec![facet(1.0), facet(-1.0)]));
}

/// Paint the abyss and its machined inner walls. Contents are inserted after
/// this pass; [`socket_rim`] is struck last so every assembly seats under it.
pub(crate) fn socket_bed(painter: &egui::Painter, rect: Rect) {
    let _void = painter.rect_filled(rect, RIM_RADIUS, ABYSS);
    let _shadow = painter.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.6_f32, Color32::from_rgb(1, 1, 2)),
    );
    let _catch = painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(RIM_WIDTH, bronze(0.26)),
    );
}

/// Paint only the lightless receiver beneath a foundry-forged socket casing.
pub(crate) fn socket_void(painter: &egui::Painter, rect: Rect) {
    let _void = painter.rect_filled(rect, RIM_RADIUS, ABYSS);
}

pub(crate) fn socket_rim(painter: &egui::Painter, rect: Rect) {
    let _rim = painter.rect_stroke(
        rect,
        RIM_RADIUS,
        Stroke::new(RIM_WIDTH, bronze(0.13)),
        egui::StrokeKind::Inside,
    );
}

/// A flat part stamped from the common bronze sheet. `crowns` face the global
/// key; `soles` face away. Supplying those die edges gives arrows and detents
/// exactly the same body, crown, and undercut.
pub(crate) fn stamp(
    painter: &egui::Painter,
    silhouette: Vec<Pos2>,
    crowns: &[[Pos2; 2]],
    soles: &[[Pos2; 2]],
    dim: f32,
) {
    let _body = painter.add(Shape::convex_polygon(
        silhouette,
        bronze(0.60 + dim),
        Stroke::NONE,
    ));
    for edge in crowns {
        let _crown = painter.line_segment(*edge, Stroke::new(STAMP_GAUGE, bronze(0.86 + dim)));
    }
    for edge in soles {
        let _sole = painter.line_segment(*edge, Stroke::new(STAMP_GAUGE, bronze(0.18 + dim)));
    }
}
