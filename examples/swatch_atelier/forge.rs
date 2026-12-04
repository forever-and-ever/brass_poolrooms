//! Shared solid-geometry builders, the anvil that forges them, spring
//! kinematics, and architectural trim for the Atelier's experimental exhibits.
//!
//! Every 3D swatch here is real coherent x-y-z geometry under the single
//! Poolrooms 60° key light `L = (0, -1/2, sqrt(3)/2)`, seen by an eye at
//! infinity straight above the panel.

use std::{cell::RefCell, collections::HashMap, f32::consts::TAU, ops::Deref, rc::Rc};

pub use brass_foundry::stock::{
    Sheet, VERGE, beveled_slab, cylinder_segment, cylinder_z, dish, floor_quad, plate, rod,
    sphere_dome,
};

use brass_foundry::{Camera, Mesh, Model, Pixel, Vec3, Vertex};
use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, Color32, FontId, Painter, Pos2, Rect, Shape, Vec2, pos2, vec2},
    water::{Poke, Surface},
};

use super::materials::{Material, finish};

/// What the anvil makes of a die.
#[derive(Clone, Copy, PartialEq)]
pub enum Forging {
    /// The die lit under a material law.
    Lit(Material),
    /// The die lit under a material law down an opening in the surface at
    /// height 0, where the light fails with depth: none reaches `fathom` down.
    Sunk { material: Material, fathom: f32 },
    /// The die's key-light shadow on the plane `receiver`.
    Shadow { receiver: f32, alpha: u8 },
}

/// One vertex of a forging: where it stands, the direction its feather
/// flares in (none for a vertex of the solid), and its colour.
#[derive(Clone, Copy)]
struct Struck {
    offset: Vec2,
    flare: Vec2,
    color: Color32,
}

/// One side of a facet, keyed by the pair of points it joins.
#[derive(Clone, Copy)]
struct Side {
    span: [u64; 2],
    facet: usize,
    from: u32,
    to: u32,
    apex: u32,
}

/// The sides of a forged mesh that need a feather, in painter order.
///
/// A raw triangle mesh is rasterized at one sample per pixel, so every side
/// across which the colour breaks is a staircase: a silhouette, or a crease
/// between facets shaded apart. Such a side belongs to the last-painted facet
/// meeting there. A side another facet shares, colours and all, lies within
/// one smooth surface and needs none.
fn feathered_sides(pixels: &[Pixel], indices: &[u32]) -> Vec<Side> {
    let point = |index: u32| {
        let [x, y] = pixels[index as usize].position;
        u64::from((x + 0.0).to_bits()) << 32 | u64::from((y + 0.0).to_bits())
    };
    let mut sides = Vec::with_capacity(indices.len());
    for (facet, corners) in indices.as_chunks::<3>().0.iter().enumerate() {
        for turn in 0..3 {
            let [from, to, apex] = [0, 1, 2].map(|step| corners[(turn + step) % 3]);
            let (a, b) = (point(from), point(to));
            if a != b {
                sides.push(Side {
                    span: [a.min(b), a.max(b)],
                    facet,
                    from,
                    to,
                    apex,
                });
            }
        }
    }
    sides.sort_unstable_by_key(|side| (side.span, side.facet));
    let mut feathered = sides
        .chunk_by(|a, b| a.span == b.span)
        .filter_map(|meeting| {
            let (last, earlier) = meeting.split_last()?;
            let continued = earlier.iter().any(|side| {
                [side.from, side.to] == [last.to, last.from]
                    || [side.from, side.to] == [last.from, last.to]
            });
            (!continued).then_some(*last)
        })
        .collect::<Vec<_>>();
    feathered.sort_unstable_by_key(|side| side.facet);
    feathered
}

/// The die as the atelier's eye sees it. That eye stands at infinity: every
/// sightline runs straight down -z, so no die implies a focal point and a part
/// looks the same wherever it stands. A face shows only if it leans toward the
/// eye. An upright wall is seen edge-on, which is not at all: volume is carried
/// by chamfers, crowned faces and cast shadows.
fn sighted(model: &Model, material: Material, light: impl Fn(f32) -> f32) -> Mesh {
    Camera::Parallel.compile(model, |vertex| {
        let reach = light(vertex.position.z);
        let [lit, dark] = [material, finish::ABYSS].map(|law| law.shade(vertex));
        std::array::from_fn(|channel| {
            let [lit, dark] = [lit, dark].map(|colour| f32::from(colour[channel]));
            (dark + (lit - dark) * reach).round() as u8
        })
    })
}

/// The key light's shadow of the die on the level plane `receiver`.
fn cast(model: &Model, receiver: f32, alpha: u8) -> Mesh {
    Camera::Parallel.shadow(model, receiver, alpha)
}

/// One forging: sighted, shaded, feathered, and ready to lay at any origin
/// and scale.
pub struct Forged {
    vertices: Vec<Struck>,
    indices: Vec<u32>,
}

impl Forged {
    fn new(model: &Model, forging: Forging) -> Self {
        let mesh = match forging {
            Forging::Lit(material) => sighted(model, material, |_| 1.0),
            Forging::Sunk { material, fathom } => sighted(model, material, |height| {
                (1.0 + height / fathom).clamp(0.0, 1.0)
            }),
            Forging::Shadow { receiver, alpha } => cast(model, receiver, alpha),
        };
        let mut vertices = mesh
            .vertices()
            .iter()
            .map(|pixel| {
                let [x, y] = pixel.position;
                let [r, g, b, a] = pixel.color;
                Struck {
                    offset: vec2(x, y),
                    flare: Vec2::ZERO,
                    color: Color32::from_rgba_unmultiplied(r, g, b, a),
                }
            })
            .collect::<Vec<_>>();
        let feathered = feathered_sides(mesh.vertices(), mesh.indices());
        let mut indices = Vec::with_capacity(mesh.indices().len() + feathered.len() * 6);
        let mut feathered = feathered.into_iter().peekable();
        for (facet, corners) in mesh.indices().as_chunks::<3>().0.iter().enumerate() {
            indices.extend_from_slice(corners);
            // A feather follows its facet, so nearer facets still cover it.
            while let Some(side) = feathered.next_if(|side| side.facet == facet) {
                let [from, to, apex] =
                    [side.from, side.to, side.apex].map(|index| vertices[index as usize]);
                let along = to.offset - from.offset;
                let across = vec2(along.y, -along.x).normalized();
                let flare = if across.dot(apex.offset - from.offset) > 0.0 {
                    -across
                } else {
                    across
                };
                let rim = vertices.len() as u32;
                vertices.extend([from, to].map(|foot| Struck {
                    flare,
                    color: Color32::TRANSPARENT,
                    ..foot
                }));
                indices.extend([side.from, side.to, rim + 1, side.from, rim + 1, rim]);
            }
        }
        Self { vertices, indices }
    }

    /// Lay this forging onto `laid` at `origin`, magnified by `scale`.
    pub fn lay(&self, laid: &mut Laid, origin: Pos2, scale: f32) {
        let base = laid.mesh.vertices.len() as u32;
        laid.mesh.vertices.reserve(self.vertices.len());
        laid.flares.reserve(self.vertices.len());
        for struck in &self.vertices {
            laid.mesh
                .colored_vertex(origin + struck.offset * scale, struck.color);
            laid.flares.push(struck.flare);
        }
        laid.mesh
            .indices
            .extend(self.indices.iter().map(|index| base + index));
    }
}

/// Forgings laid for one draw: a mesh and, for each of its vertices, the
/// direction its feather flares in.
#[derive(Default)]
pub struct Laid {
    mesh: egui::Mesh,
    flares: Vec<Vec2>,
}

impl Laid {
    /// Everything laid as one shape, each feather flared one physical pixel:
    /// the coverage ramp egui's tessellator gives its own shapes, and which a
    /// raw mesh must bring for itself.
    pub fn shape(mut self, pixels_per_point: f32) -> Shape {
        let feather = 1.0 / pixels_per_point;
        for (vertex, flare) in self.mesh.vertices.iter_mut().zip(&self.flares) {
            vertex.pos += *flare * feather;
        }
        Shape::mesh(self.mesh)
    }
}

/// A forging the anvil remembers, and the frame that last asked for it.
struct Recall {
    forging: Forging,
    asked: u64,
    forged: Rc<Forged>,
}

/// Every forging the present frame or the one before it asked for. The
/// benches are immediate-mode: without this memory each would reforge all of
/// its standing brass on every frame, though only a moving part's die changes.
#[derive(Default)]
struct Anvil {
    frame: u64,
    memory: HashMap<[u64; 2], Vec<Recall>>,
}

thread_local! {
    static ANVIL: RefCell<Anvil> = RefCell::default();
}

/// Forge `model`, or recall the identical forging.
pub fn forged(model: &Model, forging: Forging) -> Rc<Forged> {
    ANVIL.with_borrow_mut(|anvil| {
        let frame = anvil.frame;
        let recalls = anvil.memory.entry(brand(model)).or_default();
        if let Some(recall) = recalls.iter_mut().find(|recall| recall.forging == forging) {
            recall.asked = frame;
            return Rc::clone(&recall.forged);
        }
        let forged = Rc::new(Forged::new(model, forging));
        recalls.push(Recall {
            forging,
            asked: frame,
            forged: Rc::clone(&forged),
        });
        forged
    })
}

/// Open a frame: forget every forging the frame before did not ask for.
pub fn sweep_anvil() {
    ANVIL.with_borrow_mut(|anvil| {
        let frame = anvil.frame;
        anvil.memory.retain(|_, recalls| {
            recalls.retain(|recall| recall.asked == frame);
            !recalls.is_empty()
        });
        anvil.frame += 1;
    });
}

/// A die's identity: two independent multiply-xorshift lanes over every bit
/// of every vertex, wide enough that distinct dies never share a brand.
fn brand(model: &Model) -> [u64; 2] {
    let pair = |a: f32, b: f32| u64::from(a.to_bits()) << 32 | u64::from(b.to_bits());
    let stir = |lane: u64, by: u64| {
        let mixed = lane.wrapping_mul(by);
        mixed ^ (mixed >> 29)
    };
    let mut lanes = [
        0x243F_6A88_85A3_08D3 ^ model.triangles.len() as u64,
        0x1319_8A2E_0370_7344,
    ];
    for Vertex { position, normal } in model.triangles.iter().flatten() {
        for word in [
            pair(position.x, position.y),
            pair(position.z, normal.x),
            pair(normal.y, normal.z),
        ] {
            lanes[0] = stir(lanes[0] ^ word, 0x9E37_79B9_7F4A_7C15);
            lanes[1] = stir(lanes[1] ^ word, 0xC2B2_AE3D_27D4_EB4F);
        }
    }
    lanes
}

/// Accumulates 3D foundry shadows and lit meshes into one batched egui draw call.
pub struct ForgeBatch {
    origin: Pos2,
    scale: f32,
    laid: Laid,
}

impl ForgeBatch {
    pub fn new(origin: Pos2) -> Self {
        Self::with_scale(origin, 1.0)
    }

    pub fn with_scale(origin: Pos2, scale: f32) -> Self {
        Self {
            origin,
            scale,
            laid: Laid::default(),
        }
    }

    pub fn shadow(&mut self, model: &Model, receiver_z: f32, alpha: u8) {
        let shadow = Forging::Shadow {
            receiver: receiver_z,
            alpha,
        };
        forged(model, shadow).lay(&mut self.laid, self.origin, self.scale);
    }

    pub fn forge(&mut self, model: &Model, material: Material) {
        forged(model, Forging::Lit(material)).lay(&mut self.laid, self.origin, self.scale);
    }

    /// Forge a die that stands down an opening in the surface at height 0.
    /// It loses the light with depth, and none reaches `fathom` down.
    pub fn sink(&mut self, model: &Model, material: Material, fathom: f32) {
        forged(model, Forging::Sunk { material, fathom }).lay(
            &mut self.laid,
            self.origin,
            self.scale,
        );
    }

    pub fn paint(self, painter: &Painter) {
        if !self.laid.mesh.indices.is_empty() {
            let _ = painter.add(self.laid.shape(painter.pixels_per_point()));
        }
    }
}

/// Atelier transport for the common liner dies.
#[derive(Clone, Copy)]
pub struct Liner(brass_foundry::stock::Liner);

impl Liner {
    pub fn lining(hole: [f32; 2]) -> Self {
        Self(brass_foundry::stock::Liner::lining(hole))
    }

    pub fn berthing(part: [f32; 2]) -> Self {
        Self(brass_foundry::stock::Liner::berthing(part))
    }

    pub const fn around(clear: [f32; 2]) -> Self {
        Self(brass_foundry::stock::Liner::around(clear))
    }

    pub const fn driven(clear: [f32; 2]) -> Self {
        Self(brass_foundry::stock::Liner::driven(clear))
    }
    /// The standard mounting of a mechanism. The casing is fitted; a
    /// faceplate of `plate` is let into it, level with the surface; and a
    /// lining is driven into the aperture of half-size `aperture` through
    /// the middle of the faceplate, which whatever moves comes up through.
    pub fn faced(self, batch: &mut ForgeBatch, aperture: [f32; 2], plate: Material) {
        /// Break of the faceplate's edge.
        const BREAK: f32 = 0.4;
        self.fit(batch);
        let [wide, tall] = self.berth();
        batch.forge(&beveled_slab(0.0, 0.0, wide, tall, -1.0, 0.0, BREAK), plate);
        Self::driven(aperture).fit(batch);
    }

    /// Fit it about the batch's origin, in a hole through the surface at
    /// height 0.
    pub fn fit(self, batch: &mut ForgeBatch) {
        let [floor, lip] = self.dies();
        batch.shadow(&lip, 0.0, 150);
        batch.forge(&floor, finish::ABYSS);
        batch.forge(&lip, finish::SHEET);
    }
}

impl Deref for Liner {
    type Target = brass_foundry::stock::Liner;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<brass_foundry::stock::Liner> for Liner {
    fn from(liner: brass_foundry::stock::Liner) -> Self {
        Self(liner)
    }
}
/// Torus / cylindrical bezel ring in the x-y plane.
pub fn torus_ring(
    cx: f32,
    cy: f32,
    cz: f32,
    major_r: f32,
    minor_r: f32,
    maj_segs: usize,
    min_segs: usize,
) -> Model {
    let mut model = Model::default();
    for i in 0..maj_segs {
        let a0 = TAU * (i as f32) / (maj_segs as f32);
        let a1 = TAU * ((i + 1) as f32) / (maj_segs as f32);
        let (sa0, ca0) = a0.sin_cos();
        let (sa1, ca1) = a1.sin_cos();
        for j in 0..min_segs {
            let b0 = TAU * (j as f32) / (min_segs as f32);
            let b1 = TAU * ((j + 1) as f32) / (min_segs as f32);
            let (sb0, cb0) = b0.sin_cos();
            let (sb1, cb1) = b1.sin_cos();

            let pt = |ca: f32, sa: f32, cb: f32, sb: f32| {
                let r = major_r + minor_r * cb;
                let pos = Vec3::new(cx + r * ca, cy + r * sa, cz + minor_r * sb);
                let norm = Vec3::new(ca * cb, sa * cb, sb).normalized();
                Vertex::new(pos, norm)
            };
            model.quad([
                pt(ca0, sa0, cb0, sb0),
                pt(ca1, sa1, cb0, sb0),
                pt(ca1, sa1, cb1, sb1),
                pt(ca0, sa0, cb1, sb1),
            ]);
        }
    }
    model
}

/// Fluted cylindrical rotary knob with top bevel and rotating pointer rib.
pub fn fluted_knob(
    radius: f32,
    flute_depth: f32,
    z0: f32,
    z1: f32,
    flutes: usize,
    angle: f32,
) -> (Model, Model) {
    let mut body = Model::default();
    let segs = (flutes * 6).max(36);
    let bevel = 1.8_f32.min(radius * 0.16);
    let z_bevel = z1 - bevel * 0.7;
    let top_n = Vec3::new(0.0, 0.0, 1.0);
    let top_center = Vertex::new(Vec3::new(0.0, 0.0, z1), top_n);

    let radius_at = |theta: f32| -> f32 {
        let wave = ((theta - angle) * (flutes as f32)).cos();
        radius - flute_depth * (0.5 - 0.5 * wave)
    };
    let dr_dtheta = |theta: f32| -> f32 {
        let f = flutes as f32;
        -0.5 * flute_depth * f * ((theta - angle) * f).sin()
    };

    for i in 0..segs {
        let a0 = TAU * (i as f32) / (segs as f32);
        let a1 = TAU * ((i + 1) as f32) / (segs as f32);
        let r0 = radius_at(a0);
        let r1 = radius_at(a1);
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();

        let side_n = |c: f32, s: f32, r: f32, dr: f32| {
            let tx = dr * c - r * s;
            let ty = dr * s + r * c;
            Vec3::new(ty, -tx, 0.0).normalized()
        };
        let n0 = side_n(c0, s0, r0, dr_dtheta(a0));
        let n1 = side_n(c1, s1, r1, dr_dtheta(a1));

        let b0 = Vec3::new(r0 * c0, r0 * s0, z0);
        let b1 = Vec3::new(r1 * c1, r1 * s1, z0);
        let m0 = Vec3::new(r0 * c0, r0 * s0, z_bevel);
        let m1 = Vec3::new(r1 * c1, r1 * s1, z_bevel);
        let tr0 = (r0 - bevel).max(2.0);
        let tr1 = (r1 - bevel).max(2.0);
        let t0 = Vec3::new(tr0 * c0, tr0 * s0, z1);
        let t1 = Vec3::new(tr1 * c1, tr1 * s1, z1);

        body.quad([
            Vertex::new(b0, n0),
            Vertex::new(b1, n1),
            Vertex::new(m1, n1),
            Vertex::new(m0, n0),
        ]);
        let bn0 = (n0 * 0.72 + top_n * 0.72).normalized();
        let bn1 = (n1 * 0.72 + top_n * 0.72).normalized();
        body.quad([
            Vertex::new(m0, bn0),
            Vertex::new(m1, bn1),
            Vertex::new(t1, bn1),
            Vertex::new(t0, bn0),
        ]);
        body.triangle(top_center, Vertex::new(t0, top_n), Vertex::new(t1, top_n));
    }

    // Raised bright-cut pointer rib pointing along `angle` (0 = up / -y)
    let dir = Vec3::new(angle.sin(), -angle.cos(), 0.0);
    let inner = dir * (radius * 0.14) + Vec3::new(0.0, 0.0, z1 + 0.5);
    let outer = dir * (radius - bevel - 1.5) + Vec3::new(0.0, 0.0, z1 + 0.5);
    let pointer = cylinder_segment(inner, outer, 1.35, 1.05, 8);
    (body, pointer)
}

/// Rotate a model around an X-axis hinge line passing through `(0, pivot_y, pivot_z)`.
pub fn rotate_around_x_hinge(model: &Model, pivot_y: f32, pivot_z: f32, angle_rad: f32) -> Model {
    let (sa, ca) = angle_rad.sin_cos();
    model.transformed(
        |p| {
            let dy = p.y - pivot_y;
            let dz = p.z - pivot_z;
            Vec3::new(
                p.x,
                pivot_y + dy * ca - dz * sa,
                pivot_z + dy * sa + dz * ca,
            )
        },
        |n| Vec3::new(n.x, n.y * ca - n.z * sa, n.y * sa + n.z * ca).normalized(),
    )
}

/// Second-order spring-damper for physical widget motion.
#[derive(Clone, Copy, Debug)]
pub struct Spring1D {
    pub pos: f32,
    pub vel: f32,
    pub target: f32,
}

impl Spring1D {
    pub const fn resting(value: f32) -> Self {
        Self {
            pos: value,
            vel: 0.0,
            target: value,
        }
    }

    /// Advance with natural frequency `omega` and damping ratio `zeta`.
    /// Returns `true` while the mechanism is still settling.
    pub fn step(&mut self, dt: f32, omega: f32, zeta: f32) -> bool {
        let dt = dt.clamp(1.0 / 240.0, 1.0 / 24.0);
        let substeps = 2_u8;
        let h = dt / f32::from(substeps);
        for _ in 0..substeps {
            let accel = -omega * omega * (self.pos - self.target) - 2.0 * zeta * omega * self.vel;
            self.vel += accel * h;
            self.pos += self.vel * h;
        }
        if (self.pos - self.target).abs() < 0.0015 && self.vel.abs() < 0.004 {
            self.pos = self.target;
            self.vel = 0.0;
            false
        } else {
            true
        }
    }
}

/// High-frequency damped shudder for mechanical refusal (locked-out tap / hard stop).
#[derive(Clone, Copy, Debug, Default)]
pub struct RefusalShudder {
    pub timer: f32,
}

impl RefusalShudder {
    pub fn trigger(&mut self) {
        self.timer = 0.24;
    }

    pub fn offset(&mut self, dt: f32) -> (f32, bool) {
        if self.timer <= 0.0 {
            return (0.0, false);
        }
        self.timer = (self.timer - dt).max(0.0);
        let env = (self.timer / 0.24).powi(2);
        let dx = (self.timer * 88.0).sin() * 2.6 * env;
        (dx, self.timer > 0.0)
    }
}

pub fn frame_dt(ctx: &egui::Context) -> f32 {
    ctx.input(|i| i.stable_dt).clamp(1.0 / 240.0, 1.0 / 20.0)
}

/// Emit opposing tangential impulses on opposite flanks of a rotating dial.
pub fn swirl_wake(water: &mut Surface, center: Pos2, radius: f32, angular_delta: f32) {
    let mag = angular_delta.abs().clamp(0.05, 1.6);
    let sign = angular_delta.signum();
    let patch = Vec2::splat((radius * 0.72).clamp(10.0, 26.0));
    let top = Rect::from_center_size(center + vec2(0.0, -radius * 0.62), patch);
    let bot = Rect::from_center_size(center + vec2(0.0, radius * 0.62), patch);
    water.poke(top, Poke::slide(1.35 * mag, sign * 18.0 * mag));
    water.poke(bot, Poke::slide(1.35 * mag, -sign * 18.0 * mag));
}

/// Emit a tight concentric metallic pipe-tap refusal wave.
pub fn refusal_ping(water: &mut Surface, rect: Rect) {
    let tiny = Rect::from_center_size(rect.center(), Vec2::splat(10.0));
    water.poke(tiny, Poke::ring(1.65));
}

/// Paint engraved inscription text with a crisp 1px recessed soot keyline.
pub fn paint_engraved_text(
    painter: &Painter,
    center: Pos2,
    text: impl Into<String>,
    font: FontId,
    ink: Color32,
    soot: Color32,
) {
    let text = text.into();
    let galley_soot = painter.layout_no_wrap(text.clone(), font.clone(), soot);
    let galley_ink = painter.layout_no_wrap(text, font, ink);
    let origin = center - galley_ink.size() * 0.5;
    painter.galley(origin + vec2(0.0, 1.0), galley_soot, soot);
    painter.galley(origin, galley_ink, ink);
}

/// Milled 3D V-groove + bronze inlay rule (replacement for flat `ui.separator()`).
pub fn brass_rule(ui: &mut egui::Ui) {
    let width = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 10.0), egui::Sense::hover());
    let mut batch = ForgeBatch::new(rect.center());
    let hw = width * 0.5;
    let groove = floor_quad(hw, 1.8, -0.4);
    batch.forge(&groove, finish::ABYSS);
    let bar = beveled_slab(0.0, 0.0, (hw - 6.0).max(8.0), 1.35, -0.2, 1.1, 0.45);
    batch.shadow(&bar, -0.4, 150);
    batch.forge(&bar, finish::MACHINED);
    let rivet_l = sphere_dome(-(hw - 4.0), 0.0, 0.3, 2.2, 2.2, 1.4, 4, 8, true);
    let rivet_r = sphere_dome(hw - 4.0, 0.0, 0.3, 2.2, 2.2, 1.4, 4, 8, true);
    batch.forge(&rivet_l, finish::DARK);
    batch.forge(&rivet_r, finish::DARK);
    batch.paint(ui.painter());
}

/// Mitered 3D bronze corner brackets around a panel or floating frame.
pub fn paint_corner_brackets(
    painter: &Painter,
    rect: Rect,
    leg: f32,
    thickness: f32,
    active: bool,
) {
    let mat = if active {
        finish::GRIPPED
    } else {
        finish::CAST
    };
    let mut batch = ForgeBatch::new(rect.center());
    let hw = rect.width() * 0.5;
    let hh = rect.height() * 0.5;
    let t = thickness;
    for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let h_bar = beveled_slab(
            sx * (hw - leg * 0.5),
            sy * (hh - t * 0.5),
            leg * 0.5,
            t * 0.5,
            0.0,
            2.0,
            0.65,
        );
        let v_bar = beveled_slab(
            sx * (hw - t * 0.5),
            sy * (hh - leg * 0.5),
            t * 0.5,
            leg * 0.5,
            0.0,
            2.0,
            0.65,
        );
        let rivet = sphere_dome(
            sx * (hw - t * 0.55),
            sy * (hh - t * 0.55),
            2.0,
            1.5,
            1.5,
            1.1,
            4,
            8,
            true,
        );
        batch.shadow(&h_bar, -0.4, 160);
        batch.shadow(&v_bar, -0.4, 160);
        batch.forge(&h_bar, mat);
        batch.forge(&v_bar, mat);
        batch.forge(&rivet, finish::DARK);
    }
    batch.paint(painter);
}

/// Chamfered slate-and-bronze engraved inspection tag (experimental tooltip swatch).
pub fn paint_inspection_tag(
    painter: &Painter,
    center: Pos2,
    heading: &str,
    body: &str,
    style: &egui::Style,
) -> Rect {
    let head_font = TypeRole::Label.monospace(style);
    let body_font = TypeRole::Body.proportional(style);
    let head_g = painter.layout_no_wrap(heading.to_owned(), head_font, chrome::HOT);
    let body_g = painter.layout_no_wrap(body.to_owned(), body_font, chrome::TEXT);
    let w = head_g.size().x.max(body_g.size().x) + 28.0;
    let h = head_g.size().y + body_g.size().y + 20.0;
    let rect = Rect::from_center_size(center, vec2(w, h));
    let hw = w * 0.5;
    let hh = h * 0.5;

    let mut batch = ForgeBatch::new(center);
    let outer = beveled_slab(0.0, 0.0, hw, hh, 0.0, 2.6, 1.4);
    let well = floor_quad(hw - 3.0, hh - 3.0, 2.65);
    batch.shadow(&outer, -1.6, 195);
    batch.forge(&outer, finish::DARK);
    batch.forge(&well, finish::ABYSS);
    for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let pin = sphere_dome(
            sx * (hw - 5.5),
            sy * (hh - 5.5),
            2.65,
            1.3,
            1.3,
            0.9,
            3,
            6,
            true,
        );
        batch.forge(&pin, finish::MACHINED);
    }
    batch.paint(painter);

    let left = rect.left() + 14.0;
    painter.galley(pos2(left, rect.top() + 8.0), head_g, chrome::HOT);
    painter.galley(pos2(left, rect.top() + 24.0), body_g, chrome::TEXT);
    rect
}

/// Consistent dark bench bay for one swatch exhibit.
pub fn swatch_bay<R>(
    ui: &mut egui::Ui,
    title: &str,
    law: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    egui::Frame::new()
        .fill(chrome::SURFACE)
        .stroke(egui::Stroke::new(1.0, chrome::EDGE))
        .corner_radius(2)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let _ = ui.label(chrome::eyebrow(title));
            let _ = ui.label(chrome::muted(law));
            ui.add_space(10.0);
            add(ui)
        })
        .inner
}
