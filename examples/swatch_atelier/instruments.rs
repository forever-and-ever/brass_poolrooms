//! Sight glasses, annunciators, galvanometers, and the rough-enamel pigment
//! wells.

use std::f32::consts::PI;

use brass_foundry::{Model, Vec3};
use brass_poolrooms::{
    chrome::{self, Rail, TypeRole},
    egui::{self, Color32, Sense, Stroke, pos2, vec2},
    water::{Poke, Surface},
};

use super::{
    forge::{
        ForgeBatch, Liner, Spring1D, beveled_slab, cylinder_segment, cylinder_z, floor_quad,
        frame_dt, paint_engraved_text, sphere_dome,
    },
    materials::{
        ENAMEL_BONE, ENAMEL_CAUTION, ENAMEL_COBALT, ENAMEL_DANGER, ENAMEL_LOVE, ENAMEL_OPTIMAL,
        ENAMEL_SOOT, Material, finish, ink,
    },
    plates::{PlateFinish, forged_plate},
};

const PIGMENTS: [(&str, [f32; 3], u32); 7] = [
    ("DANGER", ENAMEL_DANGER, 11),
    ("LOVE", ENAMEL_LOVE, 22),
    ("CAUTION", ENAMEL_CAUTION, 33),
    ("OPTIMAL", ENAMEL_OPTIMAL, 44),
    ("COBALT", ENAMEL_COBALT, 55),
    ("BONE", ENAMEL_BONE, 66),
    ("SOOT", ENAMEL_SOOT, 77),
];

pub struct Instruments {
    galvo_target: f32,
    galvo_under: Spring1D,
    galvo_crit: Spring1D,
    galvo_over: Spring1D,
    selected_pigment: usize,
    test_plunger: Spring1D,
}

impl Default for Instruments {
    fn default() -> Self {
        Self {
            galvo_target: 0.68,
            galvo_under: Spring1D::resting(0.68),
            galvo_crit: Spring1D::resting(0.68),
            galvo_over: Spring1D::resting(0.68),
            selected_pigment: 3,
            test_plunger: Spring1D::resting(1.0),
        }
    }
}

impl Instruments {
    pub fn galvanometer(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let dt = frame_dt(ui.ctx());
        let _ = ui.horizontal(|ui| {
            let r = Rail::new(&mut self.galvo_target, 0.0..=1.0)
                .width(240.0)
                .show(ui);
            water.rail(&r);
            ui.add_space(10.0);
            let (_, kick) = forged_plate(
                ui,
                water,
                "galvo-kick",
                "IMPULSE KICK",
                None,
                PlateFinish::Caution,
                None,
                false,
                false,
                120.0,
            );
            if kick {
                self.galvo_under.vel += 6.5;
                self.galvo_crit.vel += 6.5;
                self.galvo_over.vel += 6.5;
            }
        });
        self.galvo_under.target = self.galvo_target;
        self.galvo_crit.target = self.galvo_target;
        self.galvo_over.target = self.galvo_target;
        let m1 = self.galvo_under.step(dt, 18.0, 0.20);
        let m2 = self.galvo_crit.step(dt, 14.0, 0.92);
        let m3 = self.galvo_over.step(dt, 12.0, 2.25);
        if m1 || m2 || m3 {
            ui.ctx().request_repaint();
        }

        ui.add_space(8.0);
        let _ = ui.horizontal_wrapped(|ui| {
            Self::show_galvanometer(ui, self.galvo_under.pos, "UNDERDAMPED", true);
            ui.add_space(8.0);
            Self::show_galvanometer(ui, self.galvo_crit.pos, "CRITICAL", false);
            ui.add_space(8.0);
            Self::show_galvanometer(ui, self.galvo_over.pos, "HEAVY OIL", true);
        });
    }

    fn show_galvanometer(ui: &mut egui::Ui, value: f32, title: &str, bone_face: bool) {
        let (rect, _) = ui.allocate_exact_size(vec2(168.0, 108.0), Sense::hover());
        let center = pos2(rect.center().x, rect.top() + 48.0);
        let hw = 78.0;
        let hh = 42.0;

        let mut batch = ForgeBatch::new(center);
        let face = floor_quad(hw - 7.0, hh - 7.0, 0.2);
        Liner::lining([hw, hh]).faced(&mut batch, [hw - 7.0, hh - 7.0], finish::CAST);
        batch.forge(
            &face,
            if bone_face {
                Material::BoneEnamel(0.95)
            } else {
                Material::Abyss
            },
        );

        // Pivot boss at bottom-center + hair-fine bronze needle sweeping an arc
        let pivot_y = hh - 10.0;
        let clamped = value.clamp(-0.15, 1.15);
        let sweep = -0.95 + clamped * 1.90; // radians from vertical up (-y)
        let tip = Vec3::new(sweep.sin() * 54.0, pivot_y - sweep.cos() * 54.0, 2.2);
        let needle = cylinder_segment(Vec3::new(0.0, pivot_y, 2.2), tip, 1.25, 0.45, 6);
        let boss = cylinder_z(0.0, pivot_y, 0.2, 4.4, 7.2, 5.8, 16);
        let cap = sphere_dome(0.0, pivot_y, 4.4, 3.2, 3.2, 1.8, 4, 10, true);
        batch.shadow(&needle, 0.25, 155);
        batch.forge(
            &needle,
            if bone_face {
                Material::BluedSteel(1.1)
            } else {
                Material::Polished
            },
        );
        batch.forge(&boss, Material::Darkened(1.08));
        batch.forge(&cap, Material::Bronze(1.16));
        batch.paint(ui.painter());

        // Etched arc & tick graduations on meter dial
        let p_world = center + vec2(0.0, pivot_y);
        let tick_color = if bone_face {
            Color32::from_rgb(38, 32, 24)
        } else {
            chrome::EDGE_STRONG
        };
        for i in 0..=10 {
            let a = -0.95 + (i as f32) * 0.19;
            let r_in = if i % 5 == 0 { 44.0 } else { 49.0 };
            let r_out = 56.0;
            let p0 = p_world + vec2(a.sin() * r_in, -a.cos() * r_in);
            let p1 = p_world + vec2(a.sin() * r_out, -a.cos() * r_out);
            let _ = ui.painter().line_segment(
                [p0, p1],
                Stroke::new(if i % 5 == 0 { 1.6 } else { 1.0 }, tick_color),
            );
        }
        // Danger zone arc at top right
        for s in 0..6 {
            let a0 = 0.57 + (s as f32) * 0.063;
            let a1 = a0 + 0.063;
            let p0 = p_world + vec2(a0.sin() * 58.0, -a0.cos() * 58.0);
            let p1 = p_world + vec2(a1.sin() * 58.0, -a1.cos() * 58.0);
            let _ = ui
                .painter()
                .line_segment([p0, p1], Stroke::new(2.0, Color32::from_rgb(212, 74, 40)));
        }

        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 8.0),
            format!("{title} · {:>3.0}", value.clamp(0.0, 1.0) * 100.0),
            TypeRole::Annotation.monospace(ui.style()),
            chrome::TEXT,
            ink::KEYLINE,
        );
    }

    pub fn pigment_wells(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let dt = frame_dt(ui.ctx());
        let _ = ui.horizontal(|ui| {
            // Left: 7 recessed bronze paint pans
            let _ = ui.vertical(|ui| {
                let _ = ui.horizontal_wrapped(|ui| {
                    for (i, (name, albedo, seed)) in PIGMENTS.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(vec2(54.0, 62.0), Sense::click());
                        if resp.clicked() {
                            self.selected_pigment = i;
                            self.test_plunger.vel -= 7.0;
                            water.poke(r, Poke::ring(1.6));
                        }
                        chrome::shallow_tension(ui, &resp);
                        let c = pos2(r.center().x, r.top() + 24.0);
                        let is_sel = i == self.selected_pigment;

                        let mut b = ForgeBatch::new(c);
                        // Subdivided pigment cake so procedural rough-paint grain breathes across facets
                        let mut cake = Model::default();
                        for gx in 0..3 {
                            for gy in 0..3 {
                                let x0 = -13.5 + (gx as f32) * 9.0;
                                let y0 = -13.5 + (gy as f32) * 9.0;
                                cake.append(beveled_slab(
                                    x0 + 4.5,
                                    y0 + 4.5,
                                    4.5,
                                    4.5,
                                    0.15,
                                    1.6,
                                    0.25,
                                ));
                            }
                        }
                        Liner::lining([20.0, 20.0]).faced(
                            &mut b,
                            [15.0, 15.0],
                            if is_sel {
                                Material::Bronze(1.18)
                            } else {
                                Material::Darkened(1.02)
                            },
                        );
                        b.forge(
                            &cake,
                            Material::RoughEnamel {
                                albedo: *albedo,
                                seed: *seed,
                            },
                        );
                        b.paint(ui.painter());

                        paint_engraved_text(
                            ui.painter(),
                            pos2(r.center().x, r.bottom() - 8.0),
                            *name,
                            TypeRole::Annotation.monospace(ui.style()),
                            if is_sel { chrome::HOT } else { chrome::MUTED },
                            ink::KEYLINE,
                        );
                    }
                });
            });

            ui.add_space(12.0);

            // Right: Live recoated 3D test plunger preview!
            let (name, albedo, seed) = PIGMENTS[self.selected_pigment];
            let (pr, presp) = ui.allocate_exact_size(vec2(96.0, 118.0), Sense::click());
            if presp.clicked() {
                self.test_plunger.vel -= 8.0;
                water.poke(pr, Poke::basin(2.4));
            }
            self.test_plunger.target = if presp.is_pointer_button_down_on() {
                0.10
            } else {
                1.0
            };
            if self.test_plunger.step(dt, 34.0, 0.60) {
                ui.ctx().request_repaint();
            }
            chrome::tension(ui, &presp);

            let elev = self.test_plunger.pos.clamp(0.0, 1.15);
            let cz = 1.6 + elev * 3.8;
            let pc = pos2(pr.center().x, pr.top() + 48.0);
            let mut pb = ForgeBatch::new(pc);
            let crown = beveled_slab(0.0, 0.0, 24.0, 24.0, 0.1, cz, 2.0);
            let soot = floor_quad(17.0, 17.0, cz + 0.05);
            let floor = beveled_slab(0.0, 0.0, 15.8, 15.8, cz + 0.06, cz + 0.4, 0.3);
            Liner::lining([34.0, 34.0]).faced(&mut pb, [27.0, 27.0], finish::CAST);
            pb.shadow(&crown, 0.1, 195);
            pb.forge(&crown, Material::Darkened(1.02 - 0.25 * (1.0 - elev)));
            pb.forge(&soot, Material::Abyss);
            pb.forge(&floor, Material::RoughEnamel { albedo, seed });
            // Crossed bright-cut star mark on top of the pigment well
            for a in [0.0_f32, PI * 0.5] {
                let dx = a.cos() * 8.5;
                let dy = a.sin() * 8.5;
                let bar = cylinder_segment(
                    Vec3::new(-dx, -dy, cz + 0.65),
                    Vec3::new(dx, dy, cz + 0.65),
                    1.3,
                    1.3,
                    6,
                );
                pb.forge(&bar, Material::Bronze(1.12));
            }
            pb.paint(ui.painter());

            paint_engraved_text(
                ui.painter(),
                pos2(pr.center().x, pr.bottom() - 12.0),
                format!("COAT: {name}"),
                TypeRole::Annotation.monospace(ui.style()),
                chrome::HOT,
                ink::KEYLINE,
            );
        });
    }
}
