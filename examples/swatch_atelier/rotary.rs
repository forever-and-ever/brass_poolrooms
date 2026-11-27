//! Tab 3: Fluted Rotary Wafer Switches, Concentric Vernier Barrel,
//! Machinist's XY Compound Stage, and Mechanical Odometer Drum Counter.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use brass_foundry::{Model, Vec3, Vertex};
use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, Color32, Rect, Sense, pos2, vec2},
    water::{Poke, Surface},
};

use super::{
    forge::{
        ENAMEL_CAUTION, ENAMEL_OPTIMAL, ForgeBatch, Material, Spring1D, beveled_slab,
        cylinder_segment, cylinder_z, floor_quad, fluted_knob, frame_dt, paint_engraved_text,
        recessed_casing, sphere_dome, swatch_bay, swirl_wake, tab_heading, torus_ring,
    },
    plates::{PlateFinish, forged_plate},
};

#[derive(Clone, Copy)]
struct WaferSwitch {
    positions: usize,
    index: usize,
    angle: Spring1D,
    flutes: usize,
}

impl WaferSwitch {
    fn new(positions: usize, initial: usize, flutes: usize) -> Self {
        let a = Self::angle_for(positions, initial);
        Self {
            positions,
            index: initial,
            angle: Spring1D::resting(a),
            flutes,
        }
    }

    fn angle_for(positions: usize, idx: usize) -> f32 {
        let span = 270.0_f32.to_radians();
        let start = -span * 0.5;
        let denom = (positions.saturating_sub(1)).max(1) as f32;
        start + span * (idx as f32) / denom
    }

    fn show(
        &mut self,
        ui: &mut egui::Ui,
        water: &mut Surface,
        id: impl egui::AsIdSalt,
        title: &str,
        labels: &[&str],
    ) {
        let egui_id = ui.make_persistent_id(id);
        let size = vec2(146.0, 148.0);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let center = pos2(rect.center().x, rect.top() + 66.0);
        let dial_rect = Rect::from_center_size(center, vec2(92.0, 92.0));
        let resp = ui.interact(dial_rect, egui_id, Sense::click_and_drag());

        let prev_idx = self.index;
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 4.0 {
                if scroll > 0.0 && self.index + 1 < self.positions {
                    self.index += 1;
                } else if scroll < 0.0 && self.index > 0 {
                    self.index -= 1;
                }
            }
        }
        if resp.dragged() {
            if let Some(pointer) = resp.interact_pointer_pos() {
                let d = pointer - center;
                if d.length() > 8.0 {
                    let raw = d.x.atan2(-d.y);
                    let mut best = 0;
                    let mut best_err = f32::INFINITY;
                    for i in 0..self.positions {
                        let err = (Self::angle_for(self.positions, i) - raw).abs();
                        if err < best_err {
                            best_err = err;
                            best = i;
                        }
                    }
                    self.index = best;
                }
            }
        } else if resp.clicked() {
            self.index = (self.index + 1) % self.positions;
        }

        let target_a = Self::angle_for(self.positions, self.index);
        if self.index != prev_idx {
            let delta = target_a - Self::angle_for(self.positions, prev_idx);
            self.angle.vel += delta * 6.5;
            swirl_wake(water, center, 34.0, delta);
        }

        let dt = frame_dt(ui.ctx());
        self.angle.target = target_a;
        if self.angle.step(dt, 34.0, 0.50) {
            ui.ctx().request_repaint();
        }
        chrome::tension(ui, &resp);

        let mut batch = ForgeBatch::new(center);
        // Beveled circular escutcheon + radial detent pips
        let escutcheon = cylinder_z(0.0, 0.0, 0.0, 2.2, 43.0, 40.0, 32);
        let collar = torus_ring(0.0, 0.0, 2.3, 30.0, 1.8, 28, 8);
        batch.shadow(&escutcheon, -0.5, 175);
        batch.forge(&escutcheon, Material::Darkened(1.03));
        batch.forge(&collar, Material::BluedSteel(1.1));

        for i in 0..self.positions {
            let a = Self::angle_for(self.positions, i);
            let px = a.sin() * 35.5;
            let py = -a.cos() * 35.5;
            let pip = sphere_dome(px, py, 2.3, 2.2, 2.2, 1.4, 4, 8, true);
            batch.forge(
                &pip,
                if i == self.index {
                    Material::RoughEnamel {
                        albedo: ENAMEL_CAUTION,
                        seed: i as u32,
                    }
                } else {
                    Material::Bronze(0.88)
                },
            );
        }

        // Real 3D fluted bronze cylinder rotating smoothly with dynamic cast shadow
        let (knob, pointer) = fluted_knob(26.0, 2.6, 2.2, 11.5, self.flutes, self.angle.pos);
        batch.shadow(&knob, 2.2, 195);
        batch.forge(
            &knob,
            Material::Bronze(if resp.hovered() || resp.dragged() {
                1.14
            } else {
                1.0
            }),
        );
        batch.shadow(&pointer, 11.5, 160);
        batch.forge(&pointer, Material::Polished);
        batch.paint(ui.painter());

        let active_lbl = labels.get(self.index).copied().unwrap_or("-");
        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 25.0),
            title,
            TypeRole::Annotation.monospace(ui.style()),
            chrome::MUTED,
            Color32::from_rgb(8, 7, 6),
        );
        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 10.0),
            format!("DETENT {} · {}", self.index + 1, active_lbl),
            TypeRole::Label.monospace(ui.style()),
            chrome::HOT,
            Color32::from_rgb(8, 7, 6),
        );
    }
}

pub struct RotaryTab {
    wafer_4: WaferSwitch,
    wafer_6: WaferSwitch,
    wafer_8: WaferSwitch,
    vernier_coarse: f32,
    vernier_fine: f32,
    vernier_value: f32,
    odometer_display: Spring1D,
    stage_x: Spring1D,
    stage_y: Spring1D,
    stage_dragging: bool,
}

impl Default for RotaryTab {
    fn default() -> Self {
        Self {
            wafer_4: WaferSwitch::new(4, 1, 8),
            wafer_6: WaferSwitch::new(6, 2, 12),
            wafer_8: WaferSwitch::new(8, 4, 16),
            vernier_coarse: 0.0,
            vernier_fine: 0.0,
            vernier_value: 142.8,
            odometer_display: Spring1D::resting(142.8),
            stage_x: Spring1D::resting(0.18),
            stage_y: Spring1D::resting(-0.24),
            stage_dragging: false,
        }
    }
}

impl RotaryTab {
    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        tab_heading(
            ui,
            "ROTARY WAFERS, CONCENTRIC VERNIER, XY COMPOUND STAGE & ODOMETER",
            "true in-plane rotational geometry with rotating cast shadows, tangential swirl wakes, and 2D machinist kinematics",
        );

        // 1. FLUTED ROTARY WAFER SWITCHES
        swatch_bay(
            ui,
            "01 · FLUTED ROTARY WAFER SWITCHES (DRAG, CLICK, OR SCROLL)",
            "coherent 3D fluted bronze cylinders · rotating 60° shadows · ball-detent spring snap · opposing flank swirl wakes",
            |ui| {
                let _ = ui.horizontal_wrapped(|ui| {
                    self.wafer_4.show(
                        ui,
                        water,
                        "wafer-4",
                        "4-POS MODE",
                        &["OFF", "CALM", "LIVE", "SURGE"],
                    );
                    ui.add_space(18.0);
                    self.wafer_6.show(
                        ui,
                        water,
                        "wafer-6",
                        "6-POS SCALE",
                        &["1:1", "1:2", "1:4", "1:10", "1:25", "1:50"],
                    );
                    ui.add_space(18.0);
                    self.wafer_8.show(
                        ui,
                        water,
                        "wafer-8",
                        "8-POS BEARING",
                        &["N", "NE", "E", "SE", "S", "SW", "W", "NW"],
                    );
                });
            },
        );

        ui.add_space(12.0);

        ui.columns(2, |cols| {
            // 2. CONCENTRIC VERNIER BARREL + MECHANICAL ODOMETER
            swatch_bay(
                &mut cols[0],
                "02 · CONCENTRIC VERNIER DIAL & ROLLING ODOMETER",
                "outer knurled coarse ring (+/-10) · inner scalloped fine barrel (+/-0.1) · live momentum digit drums",
                |ui| {
                    self.show_vernier_and_odometer(ui, water);
                },
            );

            // 3. MACHINIST'S XY COMPOUND STAGE (2D CROSS-SLIDE PAD)
            swatch_bay(
                &mut cols[1],
                "03 · MACHINIST'S XY COMPOUND STAGE (2D DOVETAIL PAD)",
                "orthogonal dovetail rails · rotating edge micrometers · 2D bow-wave wake · double-click springs to origin",
                |ui| {
                    self.show_xy_stage(ui, water);
                },
            );
        });
    }

    fn show_vernier_and_odometer(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _ = ui.horizontal(|ui| {
            // Concentric Dual-Ring Vernier Dial
            let size = vec2(176.0, 176.0);
            let (rect, resp) = ui.allocate_exact_size(size, Sense::drag());
            let center = rect.center();

            if resp.dragged()
                && let Some(p) = resp.interact_pointer_pos()
            {
                let dist = (p - center).length();
                let delta = (resp.drag_delta().x - resp.drag_delta().y) * 0.025;
                if dist > 38.0 {
                    // Outer coarse ring
                    self.vernier_coarse += delta;
                    self.vernier_value = (self.vernier_value + delta * 18.0).clamp(0.0, 9999.9);
                    swirl_wake(water, center, 62.0, delta * 1.4);
                } else {
                    // Inner fine drum
                    self.vernier_fine += delta * 2.0;
                    self.vernier_value = (self.vernier_value + delta * 1.2).clamp(0.0, 9999.9);
                    swirl_wake(water, center, 28.0, delta * 0.8);
                }
            }
            if resp.hovered() {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 2.0 {
                    let shift = ui.input(|i| i.modifiers.shift);
                    let step = if shift { 10.0 } else { 0.5 } * scroll.signum();
                    self.vernier_value = (self.vernier_value + step).clamp(0.0, 9999.9);
                    if shift {
                        self.vernier_coarse += step * 0.03;
                    } else {
                        self.vernier_fine += step * 0.25;
                    }
                    swirl_wake(water, center, 44.0, step * 0.08);
                }
            }
            chrome::shallow_tension(ui, &resp);

            let mut batch = ForgeBatch::new(center);
            let base = cylinder_z(0.0, 0.0, 0.0, 2.0, 76.0, 73.0, 40);
            batch.shadow(&base, -0.5, 175);
            batch.forge(&base, Material::Darkened(1.0));

            // Outer coarse knurled ring (Bronze)
            let (outer_ring, outer_ptr) = fluted_knob(64.0, 2.8, 2.0, 8.2, 24, self.vernier_coarse);
            batch.shadow(&outer_ring, 2.0, 190);
            batch.forge(&outer_ring, Material::Bronze(0.98));
            batch.forge(&outer_ptr, Material::Polished);

            // Mid blued-steel separator collar
            let sep = torus_ring(0.0, 0.0, 8.6, 41.0, 2.4, 32, 8);
            batch.forge(&sep, Material::BluedSteel(1.15));

            // Inner fine scalloped drum (Pewter/Bronze high-contrast crown)
            let (inner_drum, inner_ptr) = fluted_knob(35.0, 2.2, 8.2, 15.2, 12, self.vernier_fine);
            batch.shadow(&inner_drum, 8.2, 195);
            batch.forge(&inner_drum, Material::Pewter(1.15));
            batch.forge(&inner_ptr, Material::Bronze(1.22));
            batch.paint(ui.painter());

            ui.add_space(12.0);

            // Right column: Rolling 5-digit Mechanical Odometer + Step Plates
            let _ = ui.vertical(|ui| {
                let _ = ui.label(chrome::eyebrow("ROLLING ODOMETER (0000.0)"));
                ui.add_space(6.0);
                self.show_odometer(ui);
                ui.add_space(10.0);
                let _ = ui.horizontal_wrapped(|ui| {
                    for (lbl, delta, fin) in [
                        ("+1", 1.0, PlateFinish::Bronze),
                        ("+10", 10.0, PlateFinish::Bronze),
                        ("+100", 100.0, PlateFinish::Caution),
                        ("ZERO", -9999.9, PlateFinish::Danger),
                    ] {
                        let (_, hit) = forged_plate(
                            ui,
                            water,
                            ("odo-step", lbl),
                            lbl,
                            None,
                            fin,
                            None,
                            false,
                            false,
                            60.0,
                        );
                        if hit {
                            self.vernier_value = (self.vernier_value + delta).clamp(0.0, 9999.9);
                            self.vernier_coarse += delta * 0.02;
                            self.vernier_fine += delta * 0.15;
                        }
                    }
                });
                ui.add_space(6.0);
                let _ = ui.label(chrome::muted(
                    "Drag outer ring for coarse · inner drum for fine · Shift+Wheel for 10x.",
                ));
            });
        });
    }

    fn show_odometer(&mut self, ui: &mut egui::Ui) {
        let dt = frame_dt(ui.ctx());
        self.odometer_display.target = self.vernier_value;
        if self.odometer_display.step(dt, 20.0, 0.72) {
            ui.ctx().request_repaint();
        }
        let val = self.odometer_display.pos.clamp(0.0, 9999.9);
        let tenths = val * 10.0;

        let drum_w = 34.0;
        let drum_h = 54.0;
        let gap = 4.0;
        let total_w = drum_w * 5.0 + gap * 4.0 + 20.0;
        let total_h = drum_h + 16.0;
        let (rect, _) = ui.allocate_exact_size(vec2(total_w, total_h), Sense::hover());

        let hw = total_w * 0.5;
        let hh = total_h * 0.5;
        let mut batch = ForgeBatch::new(rect.center());
        let casing = recessed_casing(hw, hh, hw - 6.0, hh - 6.0, 0.0, 3.0, 1.2);
        let cavity = floor_quad(hw - 6.0, hh - 6.0, 0.08);
        batch.shadow(&casing, -0.5, 170);
        batch.forge(&casing, Material::Darkened(1.06));
        batch.forge(&cavity, Material::Abyss);

        let divisors = [10_000.0_f32, 1_000.0, 100.0, 10.0, 1.0];
        let start_x = -(total_w * 0.5) + 10.0 + drum_w * 0.5;
        let mut drum_centers = Vec::with_capacity(5);
        for (i, &div) in divisors.iter().enumerate() {
            let cx = start_x + (i as f32) * (drum_w + gap);
            let drum_r = drum_h * 0.48;
            let segs = 12;
            let mut cyl = Model::default();
            for s in 0..segs {
                let a0 = -FRAC_PI_2 + PI * (s as f32) / (segs as f32);
                let a1 = -FRAC_PI_2 + PI * ((s + 1) as f32) / (segs as f32);
                let (s0, c0) = a0.sin_cos();
                let (s1, c1) = a1.sin_cos();
                let n0 = Vec3::new(0.0, s0, c0).normalized();
                let n1 = Vec3::new(0.0, s1, c1).normalized();
                let dhw = drum_w * 0.45;
                cyl.quad([
                    Vertex::new(Vec3::new(cx - dhw, drum_r * s0, 0.6 + 8.0 * c0), n0),
                    Vertex::new(Vec3::new(cx + dhw, drum_r * s0, 0.6 + 8.0 * c0), n0),
                    Vertex::new(Vec3::new(cx + dhw, drum_r * s1, 0.6 + 8.0 * c1), n1),
                    Vertex::new(Vec3::new(cx - dhw, drum_r * s1, 0.6 + 8.0 * c1), n1),
                ]);
            }
            // Tenths wheel is warm bone enamel for decimal contrast!
            batch.forge(
                &cyl,
                if i == 4 {
                    Material::BoneEnamel(0.95)
                } else {
                    Material::Darkened(0.94)
                },
            );
            drum_centers.push((rect.center().x + cx, div, i == 4));
        }
        batch.paint(ui.painter());

        let clip_rect = rect.shrink2(vec2(8.0, 9.0));
        let painter = ui.painter().with_clip_rect(clip_rect);
        for (world_x, div, is_tenths) in drum_centers {
            let continuous = (tenths / div).rem_euclid(10.0);
            let base = continuous.floor() as i32;
            let frac = continuous - (base as f32);
            // Mechanical Geneva carry: higher wheels only roll during the last 10% of the previous decade
            let carry_frac = if div > 1.0 {
                ((frac - 0.90) / 0.10).clamp(0.0, 1.0)
            } else {
                frac
            };
            for off in -1..=1 {
                let d = (base + off).rem_euclid(10);
                let rel = (off as f32) - carry_frac;
                let y = rect.center().y + rel * 24.0;
                let alpha = (1.0 - rel.abs() * 0.85).clamp(0.0, 1.0);
                let ink = if is_tenths {
                    Color32::from_rgba_unmultiplied(22, 18, 14, (alpha * 255.0) as u8)
                } else {
                    Color32::from_rgba_unmultiplied(235, 197, 151, (alpha * 255.0) as u8)
                };
                paint_engraved_text(
                    &painter,
                    pos2(world_x, y),
                    format!("{d}"),
                    TypeRole::Heading.monospace(ui.style()),
                    ink,
                    Color32::from_rgba_unmultiplied(6, 5, 5, (alpha * 180.0) as u8),
                );
            }
        }
        // Decimal jewel dot between ones & tenths drums
        let dot_x = rect.right() - 10.0 - drum_w - gap * 0.5;
        let _ = ui
            .painter()
            .circle_filled(pos2(dot_x, rect.center().y + 12.0), 2.4, chrome::HOT);
    }

    fn show_xy_stage(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let side = 196.0;
        let (rect, resp) =
            ui.allocate_exact_size(vec2(side + 30.0, side + 26.0), Sense::click_and_drag());
        let pad_center = pos2(
            rect.left() + side * 0.5 + 14.0,
            rect.top() + side * 0.5 + 6.0,
        );
        let pad_hw = side * 0.5 - 12.0;

        if resp.double_clicked() {
            self.stage_x.target = 0.0;
            self.stage_y.target = 0.0;
            self.stage_dragging = false;
            water.poke(rect, Poke::basin(2.5));
        } else if resp.dragged() {
            self.stage_dragging = true;
            if let Some(p) = resp.interact_pointer_pos() {
                let nx = ((p.x - pad_center.x) / (pad_hw - 14.0)).clamp(-1.0, 1.0);
                let ny = ((p.y - pad_center.y) / (pad_hw - 14.0)).clamp(-1.0, 1.0);
                let delta = resp.drag_delta();
                self.stage_x.pos = nx;
                self.stage_x.target = nx;
                self.stage_x.vel = 0.0;
                self.stage_y.pos = ny;
                self.stage_y.target = ny;
                self.stage_y.vel = 0.0;
                if delta.length() > 0.3 {
                    let puck_r = Rect::from_center_size(
                        pad_center + vec2(nx * (pad_hw - 14.0), ny * (pad_hw - 14.0)),
                        vec2(26.0, 26.0),
                    );
                    water.poke(puck_r, Poke::slide(1.3, delta.x * 2.2));
                    if delta.y.abs() > 0.4 {
                        water.poke(puck_r, Poke::drag(1.1, delta.y * 2.0));
                    }
                }
            }
        } else {
            self.stage_dragging = false;
        }

        let dt = frame_dt(ui.ctx());
        let mx = !self.stage_dragging && self.stage_x.step(dt, 24.0, 0.56);
        let my = !self.stage_dragging && self.stage_y.step(dt, 24.0, 0.56);
        if mx || my {
            ui.ctx().request_repaint();
        }
        chrome::shallow_tension(ui, &resp);

        let px = self.stage_x.pos * (pad_hw - 14.0);
        let py = self.stage_y.pos * (pad_hw - 14.0);

        let mut batch = ForgeBatch::new(pad_center);
        let frame_hw = side * 0.5;
        let casing = recessed_casing(frame_hw, frame_hw, pad_hw, pad_hw, 0.0, 3.2, 1.4);
        let bed = floor_quad(pad_hw, pad_hw, 0.08);
        batch.shadow(&casing, -0.5, 180);
        batch.forge(&casing, Material::Darkened(1.04));
        batch.forge(&bed, Material::Abyss);

        // Origin crosshair grooves
        let h_groove = beveled_slab(0.0, 0.0, pad_hw - 4.0, 0.6, 0.1, 0.4, 0.0);
        let v_groove = beveled_slab(0.0, 0.0, 0.6, pad_hw - 4.0, 0.1, 0.4, 0.0);
        batch.forge(&h_groove, Material::Darkened(0.65));
        batch.forge(&v_groove, Material::Darkened(0.65));

        // Moving X & Y orthogonal blued-steel dovetail carriage rods
        let rail_y = cylinder_segment(
            Vec3::new(-pad_hw + 1.0, py, 2.2),
            Vec3::new(pad_hw - 1.0, py, 2.2),
            1.6,
            1.6,
            8,
        );
        let rail_x = cylinder_segment(
            Vec3::new(px, -pad_hw + 1.0, 3.8),
            Vec3::new(px, pad_hw - 1.0, 3.8),
            1.6,
            1.6,
            8,
        );
        batch.shadow(&rail_y, 0.1, 165);
        batch.shadow(&rail_x, 0.1, 165);
        batch.forge(&rail_y, Material::BluedSteel(1.12));
        batch.forge(&rail_x, Material::BluedSteel(1.18));

        // Edge micrometer knobs rotating proportionally to X and Y displacement
        let (x_mic, _) = fluted_knob(9.5, 1.2, 1.0, 6.2, 10, self.stage_x.pos * TAU * 1.5);
        let x_mic = x_mic.transformed(|p| Vec3::new(p.x + frame_hw + 8.0, p.y, p.z), |n| n);
        let (y_mic, _) = fluted_knob(9.5, 1.2, 1.0, 6.2, 10, self.stage_y.pos * TAU * 1.5);
        let y_mic = y_mic.transformed(|p| Vec3::new(p.x, p.y + frame_hw + 8.0, p.z), |n| n);
        batch.shadow(&x_mic, 0.0, 175);
        batch.shadow(&y_mic, 0.0, 175);
        batch.forge(&x_mic, Material::Bronze(1.05));
        batch.forge(&y_mic, Material::Bronze(1.05));

        // Turned bronze compound cross-slide puck
        let puck = cylinder_z(px, py, 3.6, 11.2, 13.5, 11.8, 22);
        let jewel = sphere_dome(px, py, 11.2, 4.4, 4.4, 2.8, 5, 12, true);
        batch.shadow(&puck, 0.1, 200);
        batch.forge(
            &puck,
            Material::Bronze(if resp.hovered() || resp.dragged() {
                1.18
            } else {
                1.04
            }),
        );
        batch.forge(
            &jewel,
            Material::JewelGlass {
                tint: ENAMEL_OPTIMAL,
                glow: if self.stage_dragging { 1.1 } else { 0.45 },
            },
        );
        batch.paint(ui.painter());

        let _ = ui.label(chrome::muted(format!(
            "X = {:+0.3}  ·  Y = {:+0.3}   (double-click to spring home)",
            self.stage_x.pos, -self.stage_y.pos,
        )));
    }
}
