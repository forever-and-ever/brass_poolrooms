//! Assembly of one runner frame by frame: the cased hole, the engraved bed,
//! the rails and stanchions standing in the hole, and the runner over them.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use brass_foundry::{Model, Vec3, Vertex};
use brass_poolrooms::{
    chrome,
    egui::{self, Color32, FontId, Galley, Painter, Pos2, Rect, Shape, Stroke, pos2},
};

use super::{
    super::{Landmark, motion::Carriage},
    optics::Crystal,
    spin::*,
    works::{Bench, Facet, crystal, frame, pitched},
};
use crate::swatch_atelier::{
    forge::{plate, sphere_dome},
    lockout::{self, Edge, Grille, Wrought},
    materials::{Material, finish, ink},
};

/// One option's engraving, set in type.
pub struct Inscription {
    line: Arc<Galley>,
    gloss: Option<Arc<Galley>>,
}

impl Inscription {
    pub fn set(painter: &Painter, engraving: Engraving, line: &FontId, gloss: &FontId) -> Self {
        let set = |text: &str, font: &FontId| {
            painter.layout_no_wrap(text.to_owned(), font.clone(), Color32::PLACEHOLDER)
        };
        Self {
            line: set(engraving.line, line),
            gloss: (!engraving.gloss.is_empty()).then(|| set(engraving.gloss, gloss)),
        }
    }

    pub fn size(&self) -> egui::Vec2 {
        self.gloss.as_ref().map_or(self.line.size(), |gloss| {
            egui::vec2(
                self.line.size().x.max(gloss.size().x),
                self.line.size().y + gloss.size().y,
            )
        })
    }
}

/// Everything one frame of painting needs.
pub struct Works<'a> {
    pub spin: &'a Spin,
    pub gauge: &'a Gauge,
    pub bench: &'a Bench,
    pub carriage: Carriage,
    pub lens: Crystal,
    pub gripped: bool,
}

impl Works<'_> {
    /// Where this frame's principal parts stand on screen.
    pub fn landmarks(&self) -> Vec<Landmark> {
        let gauge = self.gauge;
        let place = self.carriage.place;
        let outline = gauge.outline();
        let flank = gauge.flank();
        let mark = |name, along: f32, across: f32| Landmark {
            name,
            at: self.bench.spot([along, across]),
            fore: across < 0.0,
        };
        let mut marks = vec![
            mark("DETENT", place, -(flank + 0.6)),
            mark("BEZEL", place + outline[0] - 8.0, 1.5 - outline[1]),
            mark(
                "SAPPHIRE CRYSTAL",
                place + gauge.window()[0] * 0.45,
                -gauge.bed + 3.0,
            ),
            mark(
                "RAIL",
                f32::midpoint(place + outline[0], gauge.ends[1]),
                -(gauge.bed + 0.5 + RAIL * 0.5),
            ),
            mark("STANCHION", gauge.ends[1] + POST * 0.5, -gauge.bed * 0.5),
            mark("SOCKET", gauge.ends[0] - SOCKET * 0.5, 1.0),
            mark(
                "GRIP",
                place - outline[0] * 0.4,
                f32::midpoint(outline[1], flank),
            ),
            mark("LINER", gauge.ends[1] - 14.0, flank + VOID + 0.3),
        ];
        // The runner hides the mark it is seated in; name one it is not.
        let bare = |station: &&f32| (**station - place).abs() > outline[0];
        if let Some(station) = gauge.stations.iter().find(bare) {
            marks.push(mark("PUNCH MARK", *station, -(flank + 0.6)));
        }
        marks
    }

    pub fn paint(&self, painter: &Painter, inscriptions: &[Inscription], locked: bool) {
        let gauge = self.gauge;
        let mut low = self.bench.fresh();
        self.casing(&mut low);
        let _ = painter.add(low.shape(painter.pixels_per_point()));

        // Everything on the engraved bed lies in the assembly plane, so the
        // crystal can show it again, displaced, through each rim facet.
        let mut high = self.bench.fresh();
        let mut cast = self.bench.fresh();
        self.fixtures(&mut high, &mut cast);
        let mut top = self.bench.fresh();
        let facets = self.runner(&mut top, &mut cast);
        if locked {
            self.grille(&mut top, &mut cast);
        }
        let mut scene = self.bed(inscriptions);
        scene.push(cast.shape(painter.pixels_per_point()));
        let floor = self
            .bench
            .rect([gauge.ends[0], -gauge.bed], [gauge.ends[1], gauge.bed]);
        let bed = painter.with_clip_rect(floor);
        bed.extend(scene.iter().cloned());
        let _ = painter.add(high.shape(painter.pixels_per_point()));
        let place = self.carriage.place;
        for facet in facets {
            let Some([along, across]) = self.lens.shift(facet.centre.z, facet.normal) else {
                continue;
            };
            let aperture = self.bench.rect(
                [facet.span[0].x + place, facet.span[0].y],
                [facet.span[1].x + place, facet.span[1].y],
            );
            let bend = self.bench.swing(along, across);
            bed.with_clip_rect(aperture)
                .extend(scene.iter().cloned().map(|mut shape| {
                    shape.translate(bend);
                    shape
                }));
        }
        let _ = painter.add(top.shape(painter.pixels_per_point()));
    }

    /// The hole through the panel and the liner that cases it. Nothing lies
    /// under the rails and stanchions that stand in it: the bed is a strip
    /// between the rails, and round them is void.
    fn casing(&self, low: &mut Bench) {
        let gauge = self.gauge;
        let [floor, lip] = gauge.casing().dies();
        let middle = f32::midpoint(gauge.ends[0], gauge.ends[1]);
        low.forge(middle, &floor, finish::ABYSS);
        low.shadow(middle, &lip, 0.0, 150);
        low.forge(middle, &lip, finish::SHEET);
    }

    /// Rails and stanchions, with the shadows they throw on the bed.
    fn fixtures(&self, high: &mut Bench, cast: &mut Bench) {
        let gauge = self.gauge;
        for side in [-1.0, 1.0] {
            let rail = gauge.rail(side);
            cast.shadow_bar(&rail, 0.0, 120);
            high.forge_bar(&rail, finish::DARK);
        }
        // The detent rides the upper outer corner of the fore rail, and a
        // punch mark is struck in that corner at every station to seat it.
        let seat = punch_mark(-gauge.flank());
        for &station in &gauge.stations {
            high.sink(station, &seat, finish::DARK, MARK[2] * 1.3);
        }

        // A stanchion is a block across both rails. A shallow socket is cut in
        // its inner face, wider at the mouth, for the runner's tongue.
        let hold = gauge.flank();
        let [root, mouth] = SOCKET_HALF;
        for (side, outward) in [(0_usize, -1.0_f32), (1, 1.0)] {
            let face = gauge.ends[side];
            let stanchion = plate(
                &[
                    [0.0, -hold],
                    [0.0, -mouth],
                    [SOCKET, -root],
                    [SOCKET, root],
                    [0.0, mouth],
                    [0.0, hold],
                    [POST, hold],
                    [POST, -hold],
                ]
                .map(|[along, across]| [outward * along, across]),
                [outward * POST * 0.5, 0.0],
                [0.0, POST_TOP],
                0.9,
            );
            cast.shadow(face, &stanchion, 0.0, 130);
            high.forge(face, &stanchion, finish::MACHINED);
            for screw in [-1.0, 1.0] {
                high.forge(
                    face + outward * POST * 0.5,
                    &sphere_dome(
                        0.0,
                        screw * (gauge.bed + 2.5),
                        POST_TOP,
                        1.3,
                        1.3,
                        0.9,
                        4,
                        8,
                        true,
                    ),
                    finish::DARK,
                );
            }
        }
    }

    /// Everything that lies flat in the engraved bed.
    fn bed(&self, inscriptions: &[Inscription]) -> Vec<Shape> {
        let gauge = self.gauge;
        let bench = self.bench;
        let scale = self.spin.scale;
        let flat = |along: f32, across: f32| bench.spot([along, across]);
        let bone = self.spin.bed == Bed::Bone;
        let floor = if bone {
            let [r, g, b, _] =
                finish::BONE.shade(Vertex::new(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0)));
            Color32::from_rgb(r, g, b)
        } else {
            ink::ABYSS
        };
        let (ink, faint, rule) = if bone {
            (ink::SOOT, ink::SOOT_FAINT, ink::SOOT_RULE)
        } else {
            (chrome::TEXT, chrome::MUTED, chrome::EDGE)
        };
        let mut scene = vec![Shape::rect_filled(
            Rect::from_two_pos(
                flat(gauge.ends[0], -gauge.bed),
                flat(gauge.ends[1], gauge.bed),
            ),
            0.0,
            floor,
        )];

        // The lamp beneath the stencil: a point source at depth under a
        // diffuser lights it as the cube of the cosine.
        let depth = gauge.pitch * 0.42;
        let glow = |along: f32, across: f32| {
            let reach = along.hypot(across) / depth;
            (1.0 + reach * reach).powf(-1.5)
        };
        if self.spin.bed == Bed::Lamplit {
            let mut pool = egui::Mesh::default();
            let rings = [0.0, 0.35, 0.7, 1.1, 1.6, 2.4, 3.6];
            let spokes = 20_u32;
            for ring in rings {
                for spoke in 0..spokes {
                    let (sine, cosine) = (2.0 * PI * spoke as f32 / spokes as f32).sin_cos();
                    let (along, across) = (ring * depth * cosine, ring * depth * sine);
                    pool.colored_vertex(
                        flat(self.carriage.place + along, across),
                        ink::LAMP.gamma_multiply(0.34 * glow(along, across)),
                    );
                }
            }
            for ring in 0..rings.len() as u32 - 1 {
                for spoke in 0..spokes {
                    let next = (spoke + 1) % spokes;
                    let (inner, outer) = (ring * spokes, (ring + 1) * spokes);
                    pool.add_triangle(inner + spoke, outer + spoke, outer + next);
                    pool.add_triangle(inner + spoke, outer + next, inner + next);
                }
            }
            scene.push(Shape::mesh(pool));
        }

        // Gutter rules between stations and an index tick at each.
        let stroke = Stroke::new(scale.max(1.0), rule);
        for pair in gauge.stations.windows(2) {
            let gutter = f32::midpoint(pair[0], pair[1]);
            scene.push(Shape::line_segment(
                [
                    flat(gutter, -gauge.bed + 3.0),
                    flat(gutter, gauge.bed - 3.0),
                ],
                stroke,
            ));
        }
        for station in &gauge.stations {
            scene.push(Shape::line_segment(
                [flat(*station, -gauge.bed), flat(*station, -gauge.bed + 2.2)],
                stroke,
            ));
        }

        for (index, (station, inscription)) in gauge.stations.iter().zip(inscriptions).enumerate() {
            if self.spin.siding && index == 0 {
                let [along, across] = gauge.window();
                scene.extend(hazard(
                    Rect::from_two_pos(
                        flat(station - along + 2.5, -across + 2.5),
                        flat(station + along - 2.5, across - 2.5),
                    ),
                    5.0 * scale,
                ));
                continue;
            }
            let lit = glow(station - self.carriage.place, 0.0);
            let (ink, faint) = if self.spin.bed == Bed::Lamplit {
                (
                    chrome::MUTED
                        .gamma_multiply(0.72)
                        .lerp_to_gamma(chrome::HOT, lit),
                    chrome::MUTED
                        .gamma_multiply(0.5)
                        .lerp_to_gamma(chrome::MUTED, lit),
                )
            } else {
                (ink, faint)
            };
            let centre = flat(*station, 0.0);
            let top = centre.y - inscription.size().y * 0.5;
            let set = |galley: &Arc<Galley>, top: f32, ink: Color32| {
                Shape::galley(
                    pos2(centre.x - galley.size().x * 0.5, top),
                    Arc::clone(galley),
                    ink,
                )
            };
            scene.push(set(&inscription.line, top, ink));
            if let Some(gloss) = &inscription.gloss {
                scene.push(set(gloss, top + inscription.line.size().y, faint));
            }
        }
        scene
    }

    /// The runner itself, which slides on the rails by friction alone.
    /// Returns the crystal's rim.
    fn runner(&self, top: &mut Bench, cast: &mut Bench) -> Vec<Facet> {
        let gauge = self.gauge;
        let place = self.carriage.place;
        let rock = self.carriage.rock;
        let window = gauge.window();
        let outline = gauge.outline();
        let flank = gauge.flank();
        let metal = if self.gripped {
            finish::GRIPPED
        } else {
            finish::MACHINED
        };
        let mount = |bench: &mut Bench, model: &Model, material| {
            bench.forge(place, &pitched(model, rock, RAIL_TOP), material);
        };

        // What leaves the frame is fixed beneath its edge, so the frame is
        // forged last and hides each root.
        for side in [-1.0, 1.0] {
            mount(
                top,
                &grip(outline[0] - GRIP_INSET, [outline[1] - 0.3, flank], side),
                finish::STRAP,
            );
        }
        // The detent: a triangular tooth off the middle of the fore edge,
        // its point out over the void. It is darkened stock, to stand out
        // from the bare grip it crosses.
        let root = outline[1] - 0.5;
        let lift = RAIL_TOP + PLY + 0.3;
        mount(
            top,
            &plate(
                &[
                    [-DETENT[0], -root],
                    [0.0, -(flank + DETENT[1])],
                    [DETENT[0], -root],
                ],
                [0.0, -(outline[1] + 1.2)],
                [lift, lift + 1.5],
                0.5,
            ),
            if self.gripped {
                finish::DARK_GRIPPED
            } else {
                finish::DARK
            },
        );
        // A tongue off each end, a little narrower than the socket it enters.
        let [narrow, broad] = SOCKET_HALF.map(|half| half - 0.4);
        for end in [-1.0, 1.0] {
            mount(
                top,
                &plate(
                    &[
                        [outline[0] - 0.5, -broad],
                        [outline[0] + TONGUE, -narrow],
                        [outline[0] + TONGUE, narrow],
                        [outline[0] - 0.5, broad],
                    ]
                    .map(|[along, across]| [end * along, across]),
                    [end * (outline[0] + TONGUE * 0.4), 0.0],
                    [SOLE, SOLE + 2.0],
                    0.35,
                ),
                metal,
            );
        }

        let (pane, facets) = crystal(window, TABLE, &RIM);
        mount(
            top,
            &pane,
            Material::Crystal {
                seat: SEAT,
                mirror: self.lens.mirror(),
            },
        );
        let bezel = frame(outline, window, [SOLE, CROWN], 1.3);
        cast.shadow(place, &pitched(&bezel, rock, RAIL_TOP), 0.0, 105);
        mount(top, &bezel, metal);
        for (end, side) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            mount(
                top,
                &sphere_dome(
                    end * (outline[0] - 2.5),
                    side * (outline[1] - 2.5),
                    CROWN,
                    1.1,
                    1.1,
                    0.7,
                    4,
                    8,
                    true,
                ),
                finish::DARK,
            );
        }
        facets
    }

    /// The Lockout Grille: the plunger's mesh, pillowed over the whole rail
    /// from one stanchion to the other. Its wires come down outside the
    /// casing, on the panel.
    fn grille(&self, top: &mut Bench, cast: &mut Bench) {
        let gauge = self.gauge;
        let [low, high] = gauge.ends;
        let travel = (high - low) * 0.5;
        let frame = gauge.outline()[1];
        let reach = gauge.flank() + DETENT[1];
        let Wrought {
            mesh,
            welds,
            fasteners,
            stud,
        } = Grille::over(Edge::about(gauge.casing().hole()), |x, y| {
            if x.abs() <= travel && y.abs() <= frame {
                CROWN
            } else if x.abs() <= travel + POST && y.abs() <= reach {
                POST_TOP
            } else {
                0.0
            }
        })
        .wrought(0.0);
        let middle = f32::midpoint(low, high);
        cast.shadow(middle, &mesh, 0.0, lockout::SHADE);
        top.forge(middle, &mesh, finish::MACHINED);
        top.forge(middle, &welds, finish::DARK);
        top.forge(middle, &fasteners, stud);
    }
}

/// The mark a pointed punch leaves when it is driven aslant into the upper
/// corner of a rail whose outer edge stands at `edge` across: half a cone, its
/// point inboard on the rail's top and its mouth open in the rail's side. It
/// is struck about the rail's top as height 0, for the light fails down it.
fn punch_mark(edge: f32) -> Model {
    const ARC: usize = 8;
    let [wide, reach, deep] = MARK;
    let apex = Vec3::new(0.0, edge - edge.signum() * reach, 0.0);
    let mouth = |step: usize| {
        let (sine, cosine) = (PI * step as f32 / ARC as f32).sin_cos();
        Vec3::new(wide * cosine, edge, -deep * sine)
    };
    let mut model = Model::default();
    for step in 0..ARC {
        let [from, to] = [mouth(step), mouth(step + 1)];
        let face = (from - apex).cross(to - apex);
        let normal = (face * face.z.signum()).normalized();
        model.triangle(
            Vertex::new(apex, normal),
            Vertex::new(from, normal),
            Vertex::new(to, normal),
        );
    }
    model
}

/// One grip: a trapezoid of sheet fixed along the frame's long edge at
/// `near`, `half` long there and flaring as it crosses the rail to the
/// rail's edge at `far`, where it is bent down round the rail into the void.
/// What it does beneath the rail is not seen. `side` is the flank it stands
/// on.
fn grip(half: f32, [near, far]: [f32; 2], side: f32) -> Model {
    const ARC: usize = 6;
    let top = RAIL_TOP + PLY;
    let wide = half + GRIP_FLARE;
    // The bend's outer skin clears the rail's edge by the sheet's own gauge.
    let turn = far + PLY - GRIP_BEND;
    // A point of the sheet's skin where it leans `lean` from level.
    let skin = |along: f32, across: f32, height: f32, lean: f32| {
        let (sine, cosine) = lean.sin_cos();
        Vertex::new(
            Vec3::new(along, side * across, height),
            Vec3::new(0.0, side * sine, cosine),
        )
    };
    let mut model = Model::default();
    model.quad([
        skin(-half, near, top, 0.0),
        skin(half, near, top, 0.0),
        skin(wide, turn, top, 0.0),
        skin(-wide, turn, top, 0.0),
    ]);
    for step in 0..ARC {
        let [from, to] = [step, step + 1].map(|step| FRAC_PI_2 * step as f32 / ARC as f32);
        let bent = |along: f32, lean: f32| {
            skin(
                along,
                turn + GRIP_BEND * lean.sin(),
                top - GRIP_BEND * (1.0 - lean.cos()),
                lean,
            )
        };
        model.quad([
            bent(-wide, from),
            bent(wide, from),
            bent(wide, to),
            bent(-wide, to),
        ]);
    }
    model
}

/// Caution hatching confined to `cell`: enamel bands at 45 degrees.
fn hazard(cell: Rect, pitch: f32) -> Vec<Shape> {
    let enamel = ink::HAZARD.gamma_multiply(0.82);
    let mut bands = Vec::new();
    let mut start = cell.left() - cell.height();
    while start < cell.right() {
        // One band is the parallelogram between two rising diagonals.
        let band = [
            pos2(start, cell.bottom()),
            pos2(start + pitch, cell.bottom()),
            pos2(start + pitch + cell.height(), cell.top()),
            pos2(start + cell.height(), cell.top()),
        ];
        let clipped = clip(&band, cell);
        if clipped.len() >= 3 {
            bands.push(Shape::convex_polygon(clipped, enamel, Stroke::NONE));
        }
        start += pitch * 2.0;
    }
    bands
}

/// Sutherland-Hodgman against the two upright edges of `cell`; the bands
/// already end on its level ones.
fn clip(polygon: &[Pos2], cell: Rect) -> Vec<Pos2> {
    let mut points = polygon.to_vec();
    for (edge, keep_above) in [(cell.left(), true), (cell.right(), false)] {
        let inside = |point: Pos2| (point.x >= edge) == keep_above || point.x == edge;
        let mut kept = Vec::with_capacity(points.len() + 2);
        for (index, &current) in points.iter().enumerate() {
            let previous = points[(index + points.len() - 1) % points.len()];
            if inside(current) != inside(previous) {
                let blend = (edge - previous.x) / (current.x - previous.x);
                kept.push(previous + (current - previous) * blend);
            }
            if inside(current) {
                kept.push(current);
            }
        }
        points = kept;
    }
    points
}
