//! Tab 4: Sight-Glass Manometers, Jewelled Bullseye Annunciators (with live
//! Radiator water pulsing for unsettled leases), Edgewise Galvanometers, and
//! Rough-Enamel Pigment Wells.

use std::f32::consts::PI;

use brass_foundry::{Model, Vec3};
use brass_poolrooms::{
    chrome::{self, Rail, TypeRole},
    egui::{self, Color32, Sense, Stroke, pos2, vec2},
    water::{Poke, Radiator, Surface},
};

use super::{
    forge::{
        ENAMEL_BONE, ENAMEL_CAUTION, ENAMEL_COBALT, ENAMEL_DANGER, ENAMEL_LOVE, ENAMEL_OPTIMAL,
        ENAMEL_SOOT, ForgeBatch, Material, Spring1D, beveled_slab, cylinder_segment, cylinder_z,
        floor_quad, frame_dt, paint_engraved_text, recessed_casing, sphere_dome, swatch_bay,
        tab_heading, torus_ring,
    },
    plates::{PlateFinish, forged_plate},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum LeasePhase {
    Idle,
    Leased { elapsed_ms: u32, will_fail: bool },
    SettledOptimal,
    Faulted,
}

const PIGMENTS: [(&str, [f32; 3], u32); 7] = [
    ("DANGER", ENAMEL_DANGER, 11),
    ("LOVE", ENAMEL_LOVE, 22),
    ("CAUTION", ENAMEL_CAUTION, 33),
    ("OPTIMAL", ENAMEL_OPTIMAL, 44),
    ("COBALT", ENAMEL_COBALT, 55),
    ("BONE", ENAMEL_BONE, 66),
    ("SOOT", ENAMEL_SOOT, 77),
];

pub struct InstrumentsTab {
    manometer_target: f32,
    manometer_level: Spring1D,
    auto_fill: bool,
    lease: LeasePhase,
    galvo_target: f32,
    galvo_under: Spring1D,
    galvo_crit: Spring1D,
    galvo_over: Spring1D,
    selected_pigment: usize,
    test_plunger: Spring1D,
    clock_sec: f32,
}

impl Default for InstrumentsTab {
    fn default() -> Self {
        Self {
            manometer_target: 0.64,
            manometer_level: Spring1D::resting(0.64),
            auto_fill: false,
            lease: LeasePhase::Leased {
                elapsed_ms: 0,
                will_fail: false,
            },
            galvo_target: 0.68,
            galvo_under: Spring1D::resting(0.68),
            galvo_crit: Spring1D::resting(0.68),
            galvo_over: Spring1D::resting(0.68),
            selected_pigment: 3,
            test_plunger: Spring1D::resting(1.0),
            clock_sec: 0.0,
        }
    }
}

impl InstrumentsTab {
    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let dt = frame_dt(ui.ctx());
        self.clock_sec += dt;

        tab_heading(
            ui,
            "INSTRUMENTS · SIGHT-GLASSES, ANNUNCIATORS, GALVANOMETERS, PIGMENT WELLS & FINE POSITIONERS",
            "determinate progress, unsettled-lease radiators, second-order analog meters, semantic rough-enamel cakes, and machinist kinematics",
        );

        ui.columns(2, |cols| {
            // 1. SIGHT-GLASS MANOMETERS
            swatch_bay(
                &mut cols[0],
                "01 · SIGHT-GLASS MANOMETERS (RETIRING EGUI::PROGRESSBAR)",
                "glass capillary tubes in machined bronze collars · damped amber liquid meniscus & floating bronze plumb",
                |ui| {
                    if self.auto_fill {
                        self.manometer_target += dt * 0.24;
                        if self.manometer_target >= 1.0 {
                            self.manometer_target = 0.0;
                        }
                        ui.ctx().request_repaint();
                    }
                    self.manometer_level.target = self.manometer_target;
                    if self.manometer_level.step(dt, 14.0, 0.44) {
                        ui.ctx().request_repaint();
                    }

                    let _ = ui.horizontal(|ui| {
                        let r = Rail::new(&mut self.manometer_target, 0.0..=1.0)
                            .width(230.0)
                            .show(ui);
                        water.rail(&r);
                        ui.add_space(10.0);
                        let (_, toggle) = forged_plate(
                            ui,
                            water,
                            "mano-cycle",
                            if self.auto_fill { "STOP SURGE" } else { "AUTO SURGE" },
                            None,
                            PlateFinish::Bronze,
                            Some(self.auto_fill),
                            false,
                            false,
                            116.0,
                        );
                        if toggle {
                            self.auto_fill = !self.auto_fill;
                        }
                    });
                    ui.add_space(10.0);
                    self.show_horizontal_manometer(ui);
                    ui.add_space(10.0);
                    let _ = ui.horizontal(|ui| {
                        Self::show_vertical_manometer(ui, self.manometer_level.pos, "PRESSURE", ENAMEL_CAUTION);
                        ui.add_space(18.0);
                        Self::show_vertical_manometer(
                            ui,
                            (1.0 - self.manometer_level.pos * 0.72).clamp(0.0, 1.0),
                            "RESERVE",
                            ENAMEL_OPTIMAL,
                        );
                        ui.add_space(18.0);
                        Self::show_vertical_manometer(
                            ui,
                            (self.manometer_level.pos * self.manometer_level.pos).clamp(0.0, 1.0),
                            "THERMAL",
                            ENAMEL_DANGER,
                        );
                    });
                },
            );

            // 2. JEWELLED BULLSEYE ANNUNCIATORS + LIVE LEASE RADIATOR
            swatch_bay(
                &mut cols[1],
                "02 · JEWELLED BULLSEYE ANNUNCIATORS & UNSETTLED LEASE",
                "faceted domed cabochon glass in knurled bronze bezels · unsettled leases continuously radiate ripples into water",
                |ui| {
                    // Advance lease state machine
                    if let LeasePhase::Leased {
                        elapsed_ms,
                        will_fail,
                    } = self.lease
                    {
                        let next_ms = elapsed_ms.saturating_add((dt * 1000.0) as u32);
                        if next_ms >= 2_400 {
                            self.lease = if will_fail {
                                LeasePhase::Faulted
                            } else {
                                LeasePhase::SettledOptimal
                            };
                        } else {
                            self.lease = LeasePhase::Leased {
                                elapsed_ms: next_ms,
                                will_fail,
                            };
                        }
                        ui.ctx().request_repaint();
                    }

                    // Static reference bank of all 5 semantic lamps
                    let pulse = 0.65 + 0.35 * (self.clock_sec * 4.2).sin();
                    let _ = ui.horizontal_wrapped(|ui| {
                        Self::show_annunciator(ui, water, "idle-lamp", "IDLE", [70.0, 68.0, 64.0], 0.05, false);
                        Self::show_annunciator(ui, water, "lease-lamp", "LEASED", ENAMEL_CAUTION, pulse * 1.15, true);
                        Self::show_annunciator(ui, water, "opt-lamp", "OPTIMAL", ENAMEL_OPTIMAL, 0.92, false);
                        Self::show_annunciator(ui, water, "caut-lamp", "CAUTION", ENAMEL_CAUTION, 0.78, false);
                        Self::show_annunciator(ui, water, "fault-lamp", "FAULT", ENAMEL_DANGER, 1.05, false);
                    });

                    ui.add_space(12.0);
                    let _ = ui.label(chrome::eyebrow("INTERACTIVE ASYNC LEASE LIFECYCLE"));
                    ui.add_space(6.0);
                    let (label, tint, glow, radiating) = match self.lease {
                        LeasePhase::Idle => ("READY", [70.0, 68.0, 64.0], 0.06, false),
                        LeasePhase::Leased { .. } => ("UNSETTLED · PULSING", ENAMEL_CAUTION, pulse * 1.25, true),
                        LeasePhase::SettledOptimal => ("CONFIRMED OPTIMAL", ENAMEL_OPTIMAL, 1.0, false),
                        LeasePhase::Faulted => ("LEASE FAULTED", ENAMEL_DANGER, 1.15, false),
                    };
                    let _ = ui.horizontal(|ui| {
                        Self::show_annunciator(ui, water, "live-lease", label, tint, glow, radiating);
                        ui.add_space(12.0);
                        let _ = ui.vertical(|ui| {
                            let (_, ok_go) = forged_plate(
                                ui,
                                water,
                                "lease-ok",
                                "START LEASE (SETTLE)",
                                None,
                                PlateFinish::Optimal,
                                None,
                                matches!(self.lease, LeasePhase::Leased { .. }),
                                false,
                                180.0,
                            );
                            if ok_go {
                                self.lease = LeasePhase::Leased {
                                    elapsed_ms: 0,
                                    will_fail: false,
                                };
                            }
                            ui.add_space(6.0);
                            let (_, fail_go) = forged_plate(
                                ui,
                                water,
                                "lease-fail",
                                "START LEASE (FAULT)",
                                None,
                                PlateFinish::Danger,
                                None,
                                matches!(self.lease, LeasePhase::Leased { .. }),
                                false,
                                180.0,
                            );
                            if fail_go {
                                self.lease = LeasePhase::Leased {
                                    elapsed_ms: 0,
                                    will_fail: true,
                                };
                            }
                            ui.add_space(6.0);
                            let (_, reset_idle) = forged_plate(
                                ui,
                                water,
                                "lease-idle",
                                "CLEAR TO IDLE",
                                None,
                                PlateFinish::Bronze,
                                None,
                                false,
                                false,
                                180.0,
                            );
                            if reset_idle {
                                self.lease = LeasePhase::Idle;
                            }
                        });
                    });
                },
            );
        });

        ui.add_space(12.0);

        ui.columns(2, |cols| {
            // 3. EDGEWISE GALVANOMETERS
            swatch_bay(
                &mut cols[0],
                "03 · EDGEWISE GALVANOMETERS (SECOND-ORDER NEEDLE DAMPING)",
                "warm bone-enamel & dark-bronze arcs · compare lively underdamped vs critical vs heavy oil damping",
                |ui| {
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
                },
            );

            // 4. ROUGH-ENAMEL PIGMENT WELLS
            swatch_bay(
                &mut cols[1],
                "04 · ROUGH-ENAMEL PIGMENT WELLS (PALETTE / COATING SWATCHES)",
                "recessed bronze paint pans extending Danger & Love procedural grain · click a well to coat the test plunger",
                |ui| {
                    self.show_pigment_wells(ui, water, dt);
                },
            );
        });
    }

    fn show_horizontal_manometer(&self, ui: &mut egui::Ui) {
        let width = ui.available_width().min(480.0);
        let height = 34.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let hw = width * 0.5;
        let hh = height * 0.5;
        let frac = self.manometer_level.pos.clamp(0.0, 1.0);

        let mut batch = ForgeBatch::new(rect.center());
        let casing = recessed_casing(hw, hh, hw - 14.0, 7.5, 0.0, 3.0, 1.2);
        let tube_bed = floor_quad(hw - 14.0, 7.5, 0.08);
        batch.shadow(&casing, -0.5, 170);
        batch.forge(&casing, Material::Darkened(1.05));
        batch.forge(&tube_bed, Material::Abyss);

        // Liquid amber column inside the recessed capillary
        let inner_w = (hw - 16.0) * 2.0;
        let fill_w = (inner_w * frac).max(2.0);
        let left_x = -(hw - 16.0);
        let col = beveled_slab(left_x + fill_w * 0.5, 0.0, fill_w * 0.5, 5.4, 0.4, 2.2, 0.8);
        batch.forge(
            &col,
            Material::JewelGlass {
                tint: ENAMEL_CAUTION,
                glow: 0.72,
            },
        );

        // Weighted turned bronze meniscus float at the fluid front
        let float_x = left_x + fill_w;
        let plumb = cylinder_segment(
            Vec3::new(float_x, -5.8, 2.2),
            Vec3::new(float_x, 5.8, 2.2),
            2.4,
            2.4,
            10,
        );
        batch.shadow(&plumb, 0.4, 185);
        batch.forge(&plumb, Material::Polished);

        // Bronze clamp collars & graduation notches
        for t in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
            let tx = left_x + inner_w * t;
            let tick = beveled_slab(tx, -(hh - 3.6), 0.7, 2.4, 2.8, 3.5, 0.2);
            batch.forge(&tick, Material::Bronze(1.12));
        }
        batch.paint(ui.painter());

        paint_engraved_text(
            ui.painter(),
            pos2(rect.right() - 28.0, rect.center().y),
            format!("{:>3.0}%", frac * 100.0),
            TypeRole::Annotation.monospace(ui.style()),
            chrome::HOT,
            Color32::from_rgb(6, 5, 5),
        );
    }

    fn show_vertical_manometer(ui: &mut egui::Ui, frac: f32, label: &str, tint: [f32; 3]) {
        let (rect, _) = ui.allocate_exact_size(vec2(64.0, 122.0), Sense::hover());
        let tube_center = pos2(rect.center().x, rect.top() + 50.0);
        let thw = 13.0;
        let thh = 46.0;
        let frac = frac.clamp(0.0, 1.0);

        let mut batch = ForgeBatch::new(tube_center);
        let casing = recessed_casing(thw, thh, 6.5, thh - 8.0, 0.0, 2.8, 1.1);
        let bed = floor_quad(6.5, thh - 8.0, 0.08);
        batch.shadow(&casing, -0.5, 170);
        batch.forge(&casing, Material::Darkened(1.04));
        batch.forge(&bed, Material::Abyss);

        let inner_h = (thh - 10.0) * 2.0;
        let fill_h = (inner_h * frac).max(2.0);
        let bot_y = thh - 10.0;
        let liquid = beveled_slab(0.0, bot_y - fill_h * 0.5, 5.0, fill_h * 0.5, 0.4, 2.2, 0.8);
        batch.forge(&liquid, Material::JewelGlass { tint, glow: 0.78 });

        let float_y = bot_y - fill_h;
        let plumb = cylinder_segment(
            Vec3::new(-5.4, float_y, 2.2),
            Vec3::new(5.4, float_y, 2.2),
            2.0,
            2.0,
            8,
        );
        batch.forge(&plumb, Material::Bronze(1.2));

        // Top & bottom machined bronze clamp collars
        for y in [-(thh - 4.0), thh - 4.0] {
            let collar = beveled_slab(0.0, y, thw + 2.0, 3.5, 1.5, 4.2, 0.9);
            batch.shadow(&collar, 1.5, 175);
            batch.forge(&collar, Material::Bronze(1.02));
        }
        batch.paint(ui.painter());

        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 16.0),
            label,
            TypeRole::Annotation.monospace(ui.style()),
            chrome::MUTED,
            Color32::from_rgb(8, 7, 6),
        );
        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 4.0),
            format!("{:>3.0}%", frac * 100.0),
            TypeRole::Annotation.monospace(ui.style()),
            chrome::TEXT,
            Color32::from_rgb(8, 7, 6),
        );
    }

    fn show_annunciator(
        ui: &mut egui::Ui,
        water: &mut Surface,
        id: &str,
        label: &str,
        tint: [f32; 3],
        glow: f32,
        radiating: bool,
    ) {
        let width = ((label.len() as f32) * 7.2 + 16.0).max(78.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 74.0), Sense::hover());
        let center = pos2(rect.center().x, rect.top() + 28.0);
        if radiating {
            water.radiate(Radiator::point(("annunciator", id), center, 0.55, 1.6));
            ui.ctx().request_repaint();
        }
        chrome::shallow_tension(ui, &resp);

        let mut batch = ForgeBatch::new(center);
        let flange = cylinder_z(0.0, 0.0, 0.0, 2.2, 22.0, 19.5, 24);
        let bezel = torus_ring(0.0, 0.0, 3.0, 15.8, 2.8, 24, 8);
        let cabochon = sphere_dome(0.0, 0.0, 2.2, 13.6, 13.6, 8.6, 8, 20, true);
        batch.shadow(&flange, -0.5, 180);
        batch.forge(&flange, Material::Darkened(1.06));
        batch.forge(&bezel, Material::Bronze(1.08));
        batch.forge(&cabochon, Material::JewelGlass { tint, glow });
        batch.paint(ui.painter());

        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 10.0),
            label,
            TypeRole::Annotation.monospace(ui.style()),
            if glow > 0.35 {
                chrome::HOT
            } else {
                chrome::MUTED
            },
            Color32::from_rgb(8, 7, 6),
        );
    }

    fn show_galvanometer(ui: &mut egui::Ui, value: f32, title: &str, bone_face: bool) {
        let (rect, _) = ui.allocate_exact_size(vec2(168.0, 108.0), Sense::hover());
        let center = pos2(rect.center().x, rect.top() + 48.0);
        let hw = 78.0;
        let hh = 42.0;

        let mut batch = ForgeBatch::new(center);
        let casing = recessed_casing(hw, hh, hw - 7.0, hh - 7.0, 0.0, 3.2, 1.3);
        let face = floor_quad(hw - 7.0, hh - 7.0, 0.2);
        batch.shadow(&casing, -0.5, 180);
        batch.forge(&casing, Material::Darkened(1.05));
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
            Color32::from_rgb(8, 7, 6),
        );
    }

    fn show_pigment_wells(&mut self, ui: &mut egui::Ui, water: &mut Surface, dt: f32) {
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
                        let pan = recessed_casing(20.0, 20.0, 15.0, 15.0, 0.0, 2.8, 1.1);
                        let soot = floor_quad(15.0, 15.0, 0.12);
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
                        b.shadow(&pan, -0.4, 175);
                        b.forge(
                            &pan,
                            if is_sel {
                                Material::Bronze(1.18)
                            } else {
                                Material::Darkened(1.02)
                            },
                        );
                        b.forge(&soot, Material::Abyss);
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
                            Color32::from_rgb(8, 7, 6),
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
            let sock = recessed_casing(34.0, 34.0, 27.0, 27.0, 0.0, 3.4, 1.5);
            let well = floor_quad(27.0, 27.0, 0.1);
            let crown = beveled_slab(0.0, 0.0, 24.0, 24.0, 0.1, cz, 2.0);
            let soot = floor_quad(17.0, 17.0, cz + 0.05);
            let floor = beveled_slab(0.0, 0.0, 15.8, 15.8, cz + 0.06, cz + 0.4, 0.3);
            pb.shadow(&sock, -0.5, 185);
            pb.forge(&sock, Material::Darkened(1.06));
            pb.forge(&well, Material::Abyss);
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
                Color32::from_rgb(8, 7, 6),
            );
        });
    }
}
