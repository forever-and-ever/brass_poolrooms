//! Assembly of one runner frame by frame: the bedplate and its drive, the
//! engraved bed, the fixtures standing on it, and the runner over them all.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use brass_foundry::{Model, Vec3, Vertex};
use brass_poolrooms::{
    chrome,
    egui::{self, Color32, FontId, Galley, Painter, Pos2, Rect, Shape, Stroke, pos2},
};

use super::{
    super::{
        Landmark,
        motion::{Carriage, NOTCH},
    },
    optics::Crystal,
    spin::*,
    works::{
        Bar, Bench, Facet, Sides, coil, crystal, extrusion, frame, mirrored, pinion, pitched,
        prism, shifted, slab,
    },
};
use crate::swatch_atelier::forge::{
    ENAMEL_CAUTION, Material, cylinder_segment, cylinder_z, sphere_dome,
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
    /// How deeply the detent ball is seated.
    pub seat: f32,
    pub lens: Crystal,
    pub gripped: bool,
}

impl Works<'_> {
    /// Where this frame's principal parts stand on screen.
    pub fn landmarks(&self) -> Vec<Landmark> {
        let gauge = self.gauge;
        let place = self.carriage.place;
        let drive = self.carriage.drive;
        let outline = gauge.outline();
        let lip = gauge.fore() + COMB;
        let first = gauge.stations.first().copied().unwrap_or(0.0);
        let mark = |name, along: f32, across: f32, height: f32| Landmark {
            name,
            at: self.bench.spot(Vec3::new(along, across, height)),
            fore: across < 0.0,
        };
        let mut marks = vec![
            mark("NOTCHED COMB", first - NOTCH - 3.0, lip - 1.2, WAY_TOP),
            mark(
                "DETENT BALL",
                place,
                lip + BALL * (1.0 - self.seat),
                2.0 + BALL,
            ),
            mark("BEZEL", place + outline[0] - 8.0, 1.5 - outline[1], CROWN),
            mark(
                "SAPPHIRE CRYSTAL",
                place + gauge.window()[0] * 0.45,
                -gauge.bed + 3.0,
                TABLE,
            ),
            mark(
                match self.spin.drive {
                    Drive::Rack => "RACK",
                    Drive::Cord => "WAY",
                },
                f32::midpoint(place + outline[0], gauge.ends[1]),
                -(gauge.bed + 0.5 + WAY * 0.5),
                WAY_TOP,
            ),
            mark(
                "STANCHION",
                gauge.ends[1] + POST * 0.5,
                -gauge.bed * 0.5,
                5.4,
            ),
            mark(
                match self.spin.arrest {
                    Arrest::Sprung => "SPRUNG BUFFER",
                    Arrest::Rubber => "RUBBER BUMPER",
                    Arrest::Dashpot => "WATER DASHPOT",
                },
                gauge.ends[0] + 4.5,
                1.0,
                STOP_AXIS,
            ),
        ];
        let [reach, lane, height] = gauge.axle();
        match (self.spin.drive, gauge.trench()) {
            (Drive::Cord, Some([near, far])) => marks.extend([
                mark(
                    "SHOE",
                    place + outline[0] + 1.2,
                    gauge.bed + 0.5 + WAY * 0.5,
                    6.0,
                ),
                mark(
                    "HITCH SPRING",
                    f32::midpoint(drive, place) - 5.0,
                    near + SLOT * 0.5,
                    -1.2,
                ),
                mark(
                    "CAPSTAN",
                    gauge.trench_along()[0] + SHEAVE + 2.0,
                    f32::midpoint(near, far),
                    PIT + 2.3,
                ),
                mark(
                    "TUNING CORD",
                    gauge.ends[1] - 20.0,
                    f32::midpoint(near, far) + SHEAVE,
                    PIT + 1.1,
                ),
            ]),
            _ => marks.push(mark("PINION", place + reach, lane, height + PINION)),
        }
        marks
    }

    pub fn paint(
        &self,
        painter: &Painter,
        inscriptions: &[Inscription],
        fitted: bool,
        locked: bool,
    ) {
        let gauge = self.gauge;
        let mut low = self.bench.fresh();
        self.bedplate(&mut low);
        if let Some(trench) = gauge.trench() {
            self.cord_drive(&mut low, trench);
            self.hitch(&mut low, trench);
            if fitted {
                self.cover(&mut low, trench);
            }
        }
        let _ = painter.add(low.shape(painter.pixels_per_point()));

        // Everything on the engraved bed lies in the assembly plane, so the
        // crystal can show it again, displaced, through each rim facet.
        let mut high = self.bench.fresh();
        let mut cast = self.bench.fresh();
        self.fixtures(&mut high, &mut cast);
        let mut top = self.bench.fresh();
        let facets = self.runner(&mut top, &mut cast);
        let mut scene = self.bed(inscriptions);
        scene.push(cast.shape(painter.pixels_per_point()));
        let floor = self.bench.rect(
            Vec3::new(gauge.ends[0], -gauge.bed, 0.0),
            Vec3::new(gauge.ends[1], gauge.bed, 0.0),
        );
        let bed = painter.with_clip_rect(floor);
        bed.extend(scene.iter().cloned());
        let _ = painter.add(high.shape(painter.pixels_per_point()));
        let station = Vec3::new(self.carriage.place, 0.0, 0.0);
        for facet in facets {
            let Some([along, across]) = self.lens.shift(facet.centre, facet.normal) else {
                continue;
            };
            let aperture = self
                .bench
                .rect(facet.span[0] + station, facet.span[1] + station);
            let bend = self.bench.swing(along, across);
            bed.with_clip_rect(aperture)
                .extend(scene.iter().cloned().map(|mut shape| {
                    shape.translate(bend);
                    shape
                }));
        }
        if locked {
            self.grille(&mut top);
        }
        let _ = painter.add(top.shape(painter.pixels_per_point()));
    }

    /// The bedplate, pierced by the drive trench if the drive runs in one.
    fn bedplate(&self, low: &mut Bench) {
        let gauge = self.gauge;
        let along = gauge.plate_along();
        let across = gauge.plate_across();
        let plate = Material::Darkened(1.0);
        let rise = [SOLE_PLATE, 0.0];
        let Some(trench) = gauge.trench() else {
            let whole = Bar {
                along,
                across,
                rise,
                bevel: 0.8,
            };
            low.shadow_span(&whole, SOLE_PLATE, 170);
            low.forge_span(&whole, plate);
            return;
        };
        let pit = gauge.trench_along();
        let fore = Bar {
            along,
            across: [across[0], trench[0]],
            rise,
            bevel: 0.8,
        };
        let aft = Bar {
            along,
            across: [trench[1], across[1]],
            rise,
            bevel: 0.8,
        };
        low.shadow_span(&aft, SOLE_PLATE, 170);
        low.forge_span(
            &Bar {
                along: pit,
                across: trench,
                rise: [PIT - 0.4, PIT],
                bevel: 0.0,
            },
            Material::Abyss,
        );
        low.forge_span(&fore, plate);
        low.forge_span(&aft, plate);
        for (side, edge) in [(0, along[0]), (1, along[1])] {
            let half = (pit[side] - edge).abs() * 0.5;
            let mut ends = [Some(0.0); 2];
            ends[side] = Some(0.8);
            low.forge(
                f32::midpoint(edge, pit[side]),
                &slab(
                    half,
                    trench,
                    rise,
                    Sides {
                        flank: [0.0; 2],
                        ends,
                    },
                ),
                plate,
            );
        }
    }

    /// How far from the clamp each end of a looped strand is tied: the hitch
    /// springs must stay clear of both wheels at every station.
    fn tether(&self, wheels: [f32; 2]) -> f32 {
        let stations = self.gauge.stations.as_slice();
        let slack = stations
            .first()
            .zip(stations.last())
            .map_or(0.0, |(first, last)| {
                (first - wheels[0]).min(wheels[1] - last)
            });
        (slack - 3.0).clamp(8.0, 20.0)
    }

    /// A tuning cord looped over a capstan and an idler. The cord is the drive;
    /// the two springs tying it to the clamp are the hitch.
    fn cord_drive(&self, low: &mut Bench, [near, far]: [f32; 2]) {
        let gauge = self.gauge;
        let pit = gauge.trench_along();
        let drive = self.carriage.drive;
        let place = self.carriage.place;
        let axis = f32::midpoint(near, far);
        let level = PIT + 1.1;
        let cord = Material::RoughEnamel {
            albedo: [186.0, 166.0, 126.0],
            seed: 3,
        };
        let sheaves = [pit[0] + SHEAVE + 2.0, pit[1] - SHEAVE - 2.0];
        let tether = self.tether(sheaves);
        let turn = drive / SHEAVE;
        for (side, station) in sheaves.into_iter().enumerate() {
            low.forge(
                station,
                &cylinder_z(0.0, axis, PIT + 0.2, PIT + 1.6, SHEAVE, SHEAVE - 0.5, 20),
                Material::Bronze(if side == 0 { 1.05 } else { 0.9 }),
            );
            let mut holes = Model::default();
            for index in 0..3 {
                let (sine, cosine) = (turn + index as f32 * 2.0 * PI / 3.0).sin_cos();
                holes.append(cylinder_z(
                    SHEAVE * 0.55 * cosine,
                    axis + SHEAVE * 0.55 * sine,
                    PIT + 1.6,
                    PIT + 1.62,
                    0.9,
                    0.9,
                    8,
                ));
            }
            low.forge(station, &holes, Material::Abyss);
            low.forge(
                station,
                &cylinder_z(0.0, axis, PIT + 1.6, PIT + 2.3, 1.5, 1.2, 10),
                Material::BluedSteel(1.1),
            );
            // The half wrap around the outside of the sheave.
            let outward = if side == 0 { -1.0 } else { 1.0 };
            let mut wrap = Model::default();
            let arc = |step: f32| {
                let (sine, cosine) = (PI * step / 8.0 - FRAC_PI_2).sin_cos();
                Vec3::new(outward * SHEAVE * cosine, axis + SHEAVE * sine, level)
            };
            for step in 0..8 {
                let step = step as f32;
                wrap.append(cylinder_segment(arc(step), arc(step + 1.0), CORD, CORD, 5));
            }
            low.forge(station, &wrap, cord);
        }
        let upper = axis - SHEAVE;
        let run = |low: &mut Bench, from: f32, to: f32, across: f32| {
            let half = (to - from) * 0.5;
            if half > 0.0 {
                low.forge(
                    f32::midpoint(from, to),
                    &cylinder_segment(
                        Vec3::new(-half, across, level),
                        Vec3::new(half, across, level),
                        CORD,
                        CORD,
                        5,
                    ),
                    cord,
                );
            }
        };
        run(low, sheaves[0], sheaves[1], axis + SHEAVE);
        run(low, sheaves[0], drive - tether, upper);
        run(low, drive + tether, sheaves[1], upper);
        for side in [-1.0, 1.0] {
            low.forge(
                place,
                &coil(
                    Vec3::new(drive - place + side * tether, upper, level),
                    Vec3::new(side * 2.0, upper, level),
                    1.3,
                    5.0,
                    0.38,
                ),
                Material::Pewter(1.3),
            );
        }
        low.forge(
            place,
            &slab(
                2.0,
                [upper - 1.6, upper + 1.6],
                [PIT + 0.3, PIT + 2.2],
                Sides::all(0.4),
            ),
            Material::Bronze(0.95),
        );
    }

    /// The arm that carries the carriage's hitch down into the trench.
    fn hitch(&self, low: &mut Bench, [near, _]: [f32; 2]) {
        let gauge = self.gauge;
        let place = self.carriage.place;
        low.forge(
            place,
            &slab(
                1.7,
                [gauge.outline()[1] - 0.6, near + SLOT - 0.2],
                [-1.6, SOLE],
                Sides::all(0.5),
            ),
            Material::Bronze(0.95),
        );
        low.forge(
            place,
            &sphere_dome(0.0, near + SLOT * 0.5, SOLE, 1.2, 1.2, 0.9, 4, 8, true),
            Material::BluedSteel(1.15),
        );
    }

    /// The screwed cover that leaves only the hitch's slot open.
    fn cover(&self, low: &mut Bench, [near, far]: [f32; 2]) {
        let gauge = self.gauge;
        let pit = gauge.trench_along();
        low.forge_span(
            &Bar {
                along: pit,
                across: [near + SLOT, far],
                rise: [-0.2, 1.0],
                bevel: 0.5,
            },
            Material::Darkened(1.1),
        );
        let screws = ((pit[1] - pit[0]) / 90.0).ceil().max(1.0);
        for index in 0..=screws as u32 {
            let station = pit[0] + 5.0 + (pit[1] - pit[0] - 10.0) * index as f32 / screws;
            low.forge(
                station,
                &sphere_dome(
                    0.0,
                    f32::midpoint(near + SLOT, far),
                    1.0,
                    1.3,
                    1.3,
                    0.8,
                    4,
                    8,
                    true,
                ),
                Material::BluedSteel(1.1),
            );
        }
    }

    /// Ways, detent comb, stanchions and stops, with the shadows they throw
    /// on the bed.
    fn fixtures(&self, high: &mut Bench, cast: &mut Bench) {
        let gauge = self.gauge;
        let steel = Material::BluedSteel(1.0);
        for side in [-1.0, 1.0] {
            let way = gauge.way(side);
            cast.shadow_span(&way, 0.0, 120);
            high.forge_span(&way, steel);
            if self.spin.drive != Drive::Rack {
                continue;
            }
            // A rack is its way with teeth standing up from it: from above,
            // a ribbing of crests and the flanks between them.
            let middle = side * (gauge.bed + 0.5 + WAY * 0.5);
            let foot = WAY_TOP - TOOTH;
            let tooth = extrusion(
                &[
                    [-0.42 * RACK_PITCH, foot],
                    [-0.17 * RACK_PITCH, WAY_TOP],
                    [0.17 * RACK_PITCH, WAY_TOP],
                    [0.42 * RACK_PITCH, foot],
                ],
                [middle - PINION_FACE * 0.5, middle + PINION_FACE * 0.5],
            );
            let span = gauge.ends.map(|end| (end / RACK_PITCH).round() as i32);
            for index in span[0] + 1..span[1] {
                high.forge(index as f32 * RACK_PITCH, &tooth, steel);
            }
        }

        // The comb: lands of blued steel whose V notches seat the ball.
        let fore = gauge.fore();
        let lip = fore + COMB;
        let apex = lip - BALL;
        let mut edges = vec![(gauge.ends[0] - POST, false)];
        edges.extend(gauge.stations.iter().map(|station| (*station, true)));
        edges.push((gauge.ends[1] + POST, false));
        for pair in edges.windows(2) {
            let [(from, from_notch), (to, to_notch)] = [pair[0], pair[1]];
            let middle = f32::midpoint(from, to);
            let mut land = vec![[from - middle, fore], [to - middle, fore]];
            if to_notch {
                land.extend([[to - middle, apex], [to - NOTCH - middle, lip]]);
            } else {
                land.push([to - middle, lip]);
            }
            if from_notch {
                land.extend([[from + NOTCH - middle, lip], [from - middle, apex]]);
            } else {
                land.push([from - middle, lip]);
            }
            high.forge(middle, &prism(&land, [0.0, WAY_TOP]), steel);
        }

        let law = self.spin.arrest.law();
        for (side, outward) in [(0_usize, -1.0_f32), (1, 1.0)] {
            let face = gauge.ends[side];
            let hold = gauge.bed + WAY + 1.5;
            let stanchion = slab(POST * 0.5, [-hold, hold], [0.0, 5.4], Sides::all(1.1));
            let post = face + outward * POST * 0.5;
            cast.shadow(post, &stanchion, 0.0, 130);
            high.forge(post, &stanchion, Material::Bronze(1.0));
            for screw in [-1.0, 1.0] {
                high.forge(
                    post,
                    &sphere_dome(
                        0.0,
                        screw * (gauge.bed + 2.5),
                        5.4,
                        1.3,
                        1.3,
                        0.9,
                        4,
                        8,
                        true,
                    ),
                    Material::BluedSteel(1.15),
                );
            }
            let depression = self.carriage.stops[side].min(law.stroke);
            for (model, material) in stop(self.spin.arrest, depression) {
                let model = if side == 0 { model } else { mirrored(&model) };
                cast.shadow(face, &model, 0.0, 110);
                high.forge(face, &model, material);
            }
        }
    }

    /// Everything that lies flat in the engraved bed.
    fn bed(&self, inscriptions: &[Inscription]) -> Vec<Shape> {
        let gauge = self.gauge;
        let bench = self.bench;
        let scale = self.spin.scale;
        let flat = |along: f32, across: f32| bench.spot(Vec3::new(along, across, 0.0));
        let bone = self.spin.bed == Bed::Bone;
        let floor = if bone {
            let [r, g, b, _] =
                Material::BoneEnamel(1.0).shade(Vertex::new(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0)));
            Color32::from_rgb(r, g, b)
        } else {
            ABYSS
        };
        let (ink, faint, rule) = if bone {
            (
                SOOT,
                Color32::from_rgb(98, 88, 74),
                Color32::from_rgb(150, 140, 122),
            )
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
                        LAMP.gamma_multiply(0.34 * glow(along, across)),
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

    /// The runner itself, rocked on its shoes. Returns the crystal's rim.
    fn runner(&self, top: &mut Bench, cast: &mut Bench) -> Vec<Facet> {
        let gauge = self.gauge;
        let place = self.carriage.place;
        let rock = self.carriage.rock;
        let window = gauge.window();
        let outline = gauge.outline();
        let mount = |bench: &mut Bench, model: &Model, material| {
            bench.forge(place, &pitched(model, rock, WAY_TOP), material);
        };

        // The detent plunger: a sprung ball in a barrel, riding the comb.
        let lip = gauge.fore() + COMB;
        let ball = lip + BALL * (1.0 - self.seat);
        mount(
            top,
            &sphere_dome(0.0, ball, 2.0, BALL, BALL, BALL, 5, 10, true),
            Material::Polished,
        );
        mount(
            top,
            &slab(
                2.6,
                [lip + BALL - 0.3, -outline[1] + 0.6],
                [0.8, SOLE + 1.4],
                Sides::all(0.7),
            ),
            Material::Darkened(1.15),
        );

        let ways = gauge.bed + 0.5 + WAY * 0.5;
        let [reach, lane, height] = gauge.axle();
        for (end, side) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            if self.spin.drive == Drive::Cord {
                mount(
                    top,
                    &shifted(
                        &slab(1.6, [-2.4, 2.4], [WAY_TOP, 6.0], Sides::all(0.6)),
                        end * (outline[0] + 1.2),
                        side * ways,
                    ),
                    Material::Darkened(1.15),
                );
                continue;
            }
            // A fork reaches out from the frame to carry the axle, and the
            // pinion rides its rack between the cheeks. The tooth in mesh
            // stands still, a rack tooth standing at every whole pitch along
            // the rail; seen from above, the teeth march across the rim.
            let stretch = reach - outline[0] + 1.3;
            for cheek in [-1.0, 1.0] {
                mount(
                    top,
                    &shifted(
                        &slab(
                            stretch * 0.5,
                            [-0.3, 0.3],
                            [height - 0.7, height + 0.7],
                            Sides::all(0.2),
                        ),
                        end * (outline[0] - 0.4 + stretch * 0.5),
                        side * lane + cheek * (PINION_FACE * 0.5 + 0.5),
                    ),
                    Material::Darkened(1.15),
                );
            }
            let turn = (place + end * reach) / PINION + PI - PI / PINION_TEETH as f32;
            let wheel = shifted(
                &pinion(PINION_TEETH, PINION, TOOTH, PINION_FACE, height, turn),
                end * reach,
                side * lane,
            );
            cast.shadow(place, &pitched(&wheel, rock, WAY_TOP), 0.0, 105);
            mount(top, &wheel, Material::Bronze(1.05));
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
        cast.shadow(place, &pitched(&bezel, rock, WAY_TOP), 0.0, 105);
        mount(
            top,
            &bezel,
            Material::Bronze(if self.gripped { 1.16 } else { 1.04 }),
        );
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
                Material::BluedSteel(1.2),
            );
        }
        facets
    }

    /// The Lockout Grille: fixed stock filling the hand volume over the rail.
    fn grille(&self, top: &mut Bench) {
        let gauge = self.gauge;
        let hold = gauge.bed + WAY + 2.0;
        let along = [gauge.ends[0] - POST * 0.5, gauge.ends[1] + POST * 0.5];
        let height = CROWN + 3.0;
        let stock = Material::BluedSteel(1.1);
        let rail = |top: &mut Bench, across: f32| {
            let half = (along[1] - along[0]) * 0.5;
            top.forge(
                f32::midpoint(along[0], along[1]),
                &cylinder_segment(
                    Vec3::new(-half, across, height),
                    Vec3::new(half, across, height),
                    0.8,
                    0.8,
                    6,
                ),
                stock,
            );
        };
        for across in [-hold, 0.0, hold] {
            rail(top, across);
        }
        let bars = ((along[1] - along[0]) / 14.0).round().max(1.0);
        for index in 0..=bars as u32 {
            let station = along[0] + (along[1] - along[0]) * index as f32 / bars;
            top.forge(
                station,
                &cylinder_segment(
                    Vec3::new(0.0, -hold, height),
                    Vec3::new(0.0, hold, height),
                    0.7,
                    0.7,
                    6,
                ),
                stock,
            );
        }
        for station in along {
            for across in [-hold, hold] {
                top.forge(
                    station,
                    &cylinder_z(0.0, across, 0.0, height, 1.3, 1.1, 8),
                    stock,
                );
            }
        }
    }
}

/// One stop at the low end of the rail, its plunger depressed by
/// `depression`, as dies standing at the stanchion's inner face.
fn stop(arrest: Arrest, depression: f32) -> Vec<(Model, Material)> {
    let on_axis = |along: f32| Vec3::new(along, 0.0, STOP_AXIS);
    let face = REACH - depression;
    match arrest {
        Arrest::Sprung => vec![
            (
                cylinder_segment(on_axis(1.0 - POST), on_axis(2.2), 2.4, 2.4, 10),
                Material::Darkened(1.15),
            ),
            (
                cylinder_segment(on_axis(2.2), on_axis(3.0), 2.9, 2.9, 10),
                Material::BluedSteel(1.1),
            ),
            (
                cylinder_segment(on_axis(3.0), on_axis(face - 1.4), 0.8, 0.8, 6),
                Material::Polished,
            ),
            (
                coil(on_axis(3.0), on_axis(face - 1.4), 2.0, 4.0, 0.42),
                Material::Pewter(1.35),
            ),
            (
                cylinder_segment(on_axis(face - 1.4), on_axis(face), 3.1, 3.1, 12),
                Material::Bronze(1.1),
            ),
        ],
        Arrest::Rubber => {
            // Rubber keeps its volume: what the block loses in length it
            // gains in girth.
            let free = REACH - 1.4;
            let length = free - depression;
            let girth = 4.2 * (free / length).sqrt();
            vec![
                (
                    shifted(
                        &slab(0.7, [-5.0, 5.0], [1.0, 9.0], Sides::all(0.5)),
                        0.7,
                        0.0,
                    ),
                    Material::Darkened(1.1),
                ),
                (
                    shifted(
                        &slab(length * 0.5, [-girth, girth], [1.6, 8.6], Sides::all(1.3)),
                        1.4 + length * 0.5,
                        0.0,
                    ),
                    Material::RoughEnamel {
                        albedo: [58.0, 52.0, 46.0],
                        seed: 7,
                    },
                ),
            ]
        }
        Arrest::Dashpot => vec![
            (
                cylinder_segment(on_axis(1.0 - POST), on_axis(4.6), 3.0, 3.0, 12),
                Material::Pewter(1.15),
            ),
            (
                cylinder_z(1.6, 0.0, STOP_AXIS + 3.0, STOP_AXIS + 3.02, 0.8, 0.8, 8),
                Material::Abyss,
            ),
            (
                cylinder_segment(on_axis(4.6), on_axis(5.4), 2.2, 2.2, 10),
                Material::BluedSteel(1.1),
            ),
            (
                cylinder_segment(on_axis(5.4), on_axis(face - 1.0), 1.1, 1.1, 8),
                Material::Polished,
            ),
            (
                cylinder_segment(on_axis(face - 1.0), on_axis(face), 2.4, 2.0, 10),
                Material::Bronze(1.1),
            ),
        ],
    }
}

/// Caution hatching confined to `cell`: enamel bands at 45 degrees.
fn hazard(cell: Rect, pitch: f32) -> Vec<Shape> {
    let [r, g, b] = ENAMEL_CAUTION;
    let enamel = Color32::from_rgb(r as u8, g as u8, b as u8).gamma_multiply(0.82);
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
