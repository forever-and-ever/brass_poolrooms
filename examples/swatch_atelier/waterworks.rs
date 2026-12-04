//! The water's chemistry, what forces it, and a caustic study.

use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2},
    water::{Chemistry, Poke, Radiator, Surface},
};

use super::{
    apparatus::variable,
    forge::{
        ForgeBatch, paint_corner_brackets, paint_engraved_text, refusal_ping, sphere_dome,
        swirl_wake, torus_ring,
    },
    materials::{ENAMEL_CAUTION, Material, ink},
    plates::{PlateFinish, forged_plate, gang_switch_bar},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum PoolTool {
    Ring = 0,
    Basin = 1,
    Sweep = 2,
    Swirl = 3,
    Refusal = 4,
    Radiator = 5,
}

impl PoolTool {
    const LABELS: [&'static str; 6] = [
        "RING",
        "BASIN",
        "BOW SWEEP",
        "VORTEX SWIRL",
        "PIPE-TAP",
        "RADIATOR",
    ];

    fn from_index(i: usize) -> Self {
        match i {
            0 => Self::Ring,
            1 => Self::Basin,
            2 => Self::Sweep,
            3 => Self::Swirl,
            4 => Self::Refusal,
            _ => Self::Radiator,
        }
    }
}

pub struct Waterworks {
    tool_idx: usize,
    radiator_norm: Option<[f32; 2]>,
    loading_active: bool,
    drain_active: bool,
    caustic_gain: f32,
    active_preset: usize,
}

impl Default for Waterworks {
    fn default() -> Self {
        Self {
            tool_idx: 3,
            radiator_norm: Some([0.74, 0.50]),
            loading_active: false,
            drain_active: false,
            caustic_gain: 0.65,
            active_preset: 0,
        }
    }
}

impl Waterworks {
    pub fn deactivate(water: &mut Surface) {
        water.hide_loading();
        water.hide_drain();
    }

    /// The production chemistry and three departures from it, over the five
    /// variables they move.
    pub fn chemistry(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let before = self.active_preset;
        let _ = gang_switch_bar(
            ui,
            water,
            "chem-presets",
            &["PRODUCTION", "MERCURY", "LAGOON", "STORM"],
            &mut self.active_preset,
            true,
        );
        if self.active_preset != before {
            apply_chemistry_preset(water, self.active_preset);
        }
        ui.add_space(8.0);
        let production = Chemistry::default();
        let mut chemistry = *water.chemistry();
        variable(
            ui,
            water,
            "WAVE SPEED",
            &mut chemistry.wave_v,
            140.0..=580.0,
            production.wave_v,
        );
        variable(
            ui,
            water,
            "DAMPING",
            &mut chemistry.wave_damp,
            0.5..=6.0,
            production.wave_damp,
        );
        variable(
            ui,
            water,
            "REFRACTION",
            &mut chemistry.refract_px,
            0.2..=3.2,
            production.refract_px,
        );
        variable(
            ui,
            water,
            "DISPERSION",
            &mut chemistry.ior_spread,
            0.0..=1.2,
            production.ior_spread,
        );
        variable(
            ui,
            water,
            "LIFT BULGE",
            &mut chemistry.bulge_px,
            2.0..=22.0,
            production.bulge_px,
        );
        *water.chemistry_mut() = chemistry;
    }

    pub fn forcing(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let phase = ui.input(|input| input.time) as f32 * 1.9;
        let _ = gang_switch_bar(
            ui,
            water,
            "pool-tool-bar",
            &PoolTool::LABELS,
            &mut self.tool_idx,
            true,
        );
        ui.add_space(8.0);

        let pool_w = ui.available_width();
        let pool_h = 190.0;
        let (pool_rect, resp) =
            ui.allocate_exact_size(vec2(pool_w, pool_h), Sense::click_and_drag());

        // Fill with exact chrome::PAGE so composite.wgsl's pool_floor mosaic shines straight through!
        let _ = ui.painter().rect_filled(pool_rect, 2.0, chrome::PAGE);
        paint_corner_brackets(ui.painter(), pool_rect, 18.0, 3.5, false);
        paint_engraved_text(
            ui.painter(),
            pos2(pool_rect.left() + 96.0, pool_rect.top() + 18.0),
            "CLICK OR DRAG IN BASIN",
            TypeRole::Annotation.monospace(ui.style()),
            Color32::from_rgba_unmultiplied(158, 147, 128, 150),
            ink::KEYLINE,
        );

        let tool = PoolTool::from_index(self.tool_idx);
        if let Some(pos) = resp.interact_pointer_pos() {
            let stamp = Rect::from_center_size(pos, vec2(26.0, 26.0));
            match tool {
                PoolTool::Ring if resp.clicked() => {
                    water.poke(stamp, Poke::ring(2.8));
                }
                PoolTool::Basin if resp.clicked() => {
                    water.poke(stamp, Poke::basin(3.2));
                }
                PoolTool::Sweep if resp.dragged() => {
                    let d = resp.drag_delta();
                    if d.length() > 0.4 {
                        water.poke(stamp, Poke::slide(2.1, d.x * 3.0));
                        if d.y.abs() > 0.5 {
                            water.poke(stamp, Poke::drag(1.8, d.y * 2.5));
                        }
                    }
                }
                PoolTool::Swirl if resp.clicked() || resp.dragged() => {
                    swirl_wake(water, pos, 36.0, 1.45);
                }
                PoolTool::Refusal if resp.clicked() => {
                    refusal_ping(water, stamp);
                }
                PoolTool::Radiator if resp.clicked() || resp.dragged() => {
                    let nx = ((pos.x - pool_rect.left()) / pool_rect.width()).clamp(0.08, 0.92);
                    let ny = ((pos.y - pool_rect.top()) / pool_rect.height()).clamp(0.12, 0.88);
                    self.radiator_norm = Some([nx, ny]);
                }
                _ => {}
            }
        }

        // Active Radiator emitter inside the pool
        if let Some([nx, ny]) = self.radiator_norm {
            let rpos = pos2(
                pool_rect.left() + nx * pool_rect.width(),
                pool_rect.top() + ny * pool_rect.height(),
            );
            water.radiate(Radiator::point("water-lab-radiator", rpos, 0.72, 1.35));
            let mut rb = ForgeBatch::new(rpos);
            let ring = torus_ring(0.0, 0.0, 1.6, 8.5, 1.6, 18, 6);
            let core = sphere_dome(0.0, 0.0, 1.2, 5.2, 5.2, 3.6, 5, 12, true);
            rb.forge(&ring, Material::Bronze(1.12));
            rb.forge(
                &core,
                Material::JewelGlass {
                    tint: ENAMEL_CAUTION,
                    glow: 0.75 + 0.35 * (phase * 2.2).sin(),
                },
            );
            rb.paint(ui.painter());
            ui.ctx().request_repaint();
        }

        // Optional LoadingRaft bouncer card right inside the pool
        if self.loading_active {
            let bouncer = Rect::from_center_size(
                pool_rect.center() + vec2(-pool_w * 0.16, 0.0),
                vec2(180.0, 84.0),
            );
            water.show_loading(ui.ctx(), bouncer);
            let _ = ui.painter().rect_filled(bouncer, 2.0, chrome::SURFACE);
            paint_corner_brackets(ui.painter(), bouncer, 16.0, 4.0, true);
            paint_engraved_text(
                ui.painter(),
                bouncer.center(),
                "LOADING",
                TypeRole::Label.monospace(ui.style()),
                chrome::HOT,
                ink::KEYLINE,
            );
        } else {
            water.hide_loading();
        }

        if self.drain_active {
            water.show_drain(ui.ctx(), pool_rect);
        } else {
            water.hide_drain();
        }

        ui.add_space(8.0);
        let _ = ui.horizontal_wrapped(|ui| {
            let (_, hit_load) = forged_plate(
                ui,
                water,
                "toggle-raft",
                if self.loading_active {
                    "STOP RAFT"
                } else {
                    "LOADING RAFT"
                },
                None,
                PlateFinish::Caution,
                Some(self.loading_active),
                false,
                false,
                126.0,
            );
            if hit_load {
                self.loading_active = !self.loading_active;
            }
            let (_, hit_drain) = forged_plate(
                ui,
                water,
                "toggle-drain",
                if self.drain_active {
                    "STOP DRAIN"
                } else {
                    "EMPTY DRAIN"
                },
                None,
                PlateFinish::Bronze,
                Some(self.drain_active),
                false,
                false,
                122.0,
            );
            if hit_drain {
                self.drain_active = !self.drain_active;
            }
            let (_, hit_thwack) = forged_plate(
                ui,
                water,
                "pool-thwack",
                "SEISMIC THWACK",
                None,
                PlateFinish::Danger,
                None,
                false,
                false,
                138.0,
            );
            if hit_thwack {
                water.thwack(pool_rect, 2.4);
            }
            let (_, hit_rad) = forged_plate(
                ui,
                water,
                "toggle-rad",
                if self.radiator_norm.is_some() {
                    "CLEAR RADIATOR"
                } else {
                    "DROP RADIATOR"
                },
                None,
                PlateFinish::Optimal,
                None,
                false,
                false,
                132.0,
            );
            if hit_rad {
                self.radiator_norm = if self.radiator_norm.is_some() {
                    None
                } else {
                    Some([0.74, 0.50])
                };
            }
        });
    }

    pub fn caustics(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        variable(
            ui,
            water,
            "CAUSTIC GAIN",
            &mut self.caustic_gain,
            0.0..=1.2,
            0.65,
        );
        ui.add_space(6.0);
        self.show_caustic_study(ui);
    }

    fn show_caustic_study(&self, ui: &mut egui::Ui) {
        let w = ui.available_width();
        let h = 72.0;
        let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let p = ui.painter();
        let _ = p.rect_filled(rect, 2.0, Color32::from_rgb(10, 9, 8));

        // Subtle sunken poolroom tile grout grid
        let tile = 22.0;
        let mut x = rect.left() + tile;
        while x < rect.right() {
            let _ = p.line_segment(
                [pos2(x, rect.top()), pos2(x, rect.bottom())],
                Stroke::new(1.0, Color32::from_rgb(20, 18, 14)),
            );
            x += tile;
        }
        let mut y = rect.top() + tile;
        while y < rect.bottom() {
            let _ = p.line_segment(
                [pos2(rect.left(), y), pos2(rect.right(), y)],
                Stroke::new(1.0, Color32::from_rgb(20, 18, 14)),
            );
            y += tile;
        }

        // Restrained golden caustic filaments computed from synthetic wave convergence (-laplacian h)
        if self.caustic_gain > 0.01 {
            let cols = 72_usize;
            let rows = 18_usize;
            let t = ui.input(|input| input.time) as f32 * 1.9;
            let mut mesh = egui::Mesh::default();
            mesh.vertices.reserve((cols + 1) * (rows + 1));
            mesh.indices.reserve(cols * rows * 6);
            for iy in 0..=rows {
                let fy = (iy as f32) / (rows as f32);
                let y = rect.top() + fy * rect.height();
                let v = fy * 3.1;
                for ix in 0..=cols {
                    let fx = (ix as f32) / (cols as f32);
                    let x = rect.left() + fx * rect.width();
                    let u = fx * 10.5;
                    let a = (u * 1.35 + t + (v * 1.9 - t * 0.65).sin()).sin();
                    let b = (u * 2.05 - t * 1.15 + v * 2.2 + (u * 0.6).cos()).cos();
                    let ridge = (1.0 - (a + b).abs().min(1.0)).powf(3.8);
                    let spark = (a * b).max(0.0).powf(2.4);
                    let conv = (ridge * 0.72 + spark * 0.48) * self.caustic_gain;
                    let alpha = (conv * 175.0).clamp(0.0, 190.0) as u8;
                    mesh.colored_vertex(
                        pos2(x, y),
                        Color32::from_rgba_unmultiplied(238, 198, 130, alpha),
                    );
                }
            }
            let stride = (cols + 1) as u32;
            for iy in 0..rows {
                for ix in 0..cols {
                    let v00 = (iy as u32) * stride + (ix as u32);
                    let v10 = v00 + 1;
                    let v01 = v00 + stride;
                    let v11 = v01 + 1;
                    mesh.indices
                        .extend_from_slice(&[v00, v10, v11, v00, v11, v01]);
                }
            }
            let _ = p.add(egui::Shape::mesh(mesh));
            ui.ctx().request_repaint();
        }
        let _ = p.rect_stroke(
            rect,
            2.0,
            Stroke::new(1.0, chrome::EDGE),
            StrokeKind::Inside,
        );
    }
}

fn apply_chemistry_preset(water: &mut Surface, preset: usize) {
    water.reset_laboratory();
    let chem = water.chemistry_mut();
    match preset {
        0 => *chem = Chemistry::default(),
        1 => {
            // Heavy Mercury: slow, dense, crisp meniscus, minimal dispersion
            chem.wave_v = 185.0;
            chem.wave_damp = 4.2;
            chem.refract_px = 1.85;
            chem.ior_spread = 0.06;
            chem.bulge_px = 15.0;
        }
        2 => {
            // Glass Lagoon: wide crystal refraction, rich dispersion, lingering ripples
            chem.wave_v = 360.0;
            chem.wave_damp = 1.1;
            chem.refract_px = 2.2;
            chem.ior_spread = 0.78;
            chem.bulge_px = 12.0;
        }
        _ => {
            // Storm Tank: fast high-energy waves
            chem.wave_v = 510.0;
            chem.wave_damp = 0.85;
            chem.refract_px = 2.6;
            chem.ior_spread = 0.52;
            chem.bulge_px = 18.0;
        }
    }
}
