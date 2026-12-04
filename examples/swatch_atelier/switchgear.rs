//! The guarded safety switch and the yoke toggle.

use std::f32::consts::FRAC_PI_2;

use brass_foundry::{Model, Vec3};
use brass_poolrooms::{
    chrome::{self, Toggle, TypeRole},
    egui::{self, Rect, Sense, pos2, vec2},
    water::{Poke, Surface},
};

use super::forge::{
    ForgeBatch, Liner, RefusalShudder, Spring1D, beveled_slab, cylinder_segment, floor_quad,
    frame_dt, paint_engraved_text, rotate_around_x_hinge,
};
use super::materials::{ENAMEL_DANGER, ENAMEL_LOVE, Material, finish, ink};

#[derive(Clone, Copy)]
struct GuardedSwitch {
    hood_open: bool,
    hood: Spring1D,
    plunger: Spring1D,
    fires: u32,
    auto_reclose: bool,
    reclose_delay: f32,
    shudder: RefusalShudder,
}

impl GuardedSwitch {
    const fn new(auto_reclose: bool) -> Self {
        Self {
            hood_open: false,
            hood: Spring1D::resting(0.0),
            plunger: Spring1D::resting(1.0),
            fires: 0,
            auto_reclose,
            reclose_delay: 0.0,
            shudder: RefusalShudder { timer: 0.0 },
        }
    }

    fn show(
        &mut self,
        ui: &mut egui::Ui,
        water: &mut Surface,
        id: impl egui::AsIdSalt,
        title: &str,
        enamel: Option<[f32; 3]>,
    ) {
        let egui_id = ui.make_persistent_id(id);
        let size = vec2(118.0, 124.0);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());

        let switch_center = pos2(rect.center().x, rect.top() + 58.0);
        let hood_rect = Rect::from_center_size(switch_center + vec2(0.0, -32.0), vec2(56.0, 22.0));
        let core_rect = Rect::from_center_size(switch_center, vec2(56.0, 56.0));

        let core_resp = ui.interact(core_rect, egui_id.with("core"), Sense::click());
        let hood_resp = ui.interact(hood_rect, egui_id.with("hood"), Sense::click());

        let dt = frame_dt(ui.ctx());
        if self.reclose_delay > 0.0 {
            self.reclose_delay = (self.reclose_delay - dt).max(0.0);
            if self.reclose_delay <= 0.0 && self.hood_open {
                self.hood_open = false;
                self.hood.vel -= 7.0;
                water.poke(core_rect, Poke::ring(1.8));
            }
            ui.ctx().request_repaint();
        }

        if hood_resp.clicked() {
            self.hood_open = !self.hood_open;
            self.reclose_delay = 0.0;
            water.poke(
                core_rect,
                Poke::slide(1.9, if self.hood_open { -18.0 } else { 18.0 }),
            );
        }

        if core_resp.clicked() {
            if self.hood_open && self.hood.pos > 0.72 {
                // FIRE! Seismic shockwave!
                self.fires = self.fires.saturating_add(1);
                self.plunger.vel -= 12.0;
                water.thwack(core_rect, 2.2);
                water.poke(core_rect, Poke::basin(3.5));
                if self.auto_reclose {
                    self.reclose_delay = 0.55;
                }
            } else {
                // First click on closed guard pops the spring hood open!
                self.hood_open = true;
                self.hood.vel += 8.0;
                water.poke(core_rect, Poke::ring(1.5));
            }
        }

        self.hood.target = if self.hood_open { 1.0 } else { 0.0 };
        let pressed =
            self.hood_open && self.hood.pos > 0.72 && core_resp.is_pointer_button_down_on();
        self.plunger.target = if pressed { 0.08 } else { 1.0 };

        let m1 = self.hood.step(dt, 24.0, 0.52);
        let m2 = self.plunger.step(dt, 38.0, 0.65);
        let (dx, m3) = self.shudder.offset(dt);
        if m1 || m2 || m3 {
            ui.ctx().request_repaint();
        }
        chrome::tension(ui, &core_resp);

        let center = switch_center + vec2(dx, 0.0);
        let mut batch = ForgeBatch::new(center);

        // Deep heavy bronze casing + abyss well
        Liner::lining([27.0, 27.0]).faced(&mut batch, [21.0, 21.0], finish::CAST);

        // Inner plunger (danger vermilion / love / bare bronze)
        let elev = self.plunger.pos.clamp(0.0, 1.15);
        let crown_z = 1.6 + elev * 3.4;
        let crown = beveled_slab(0.0, 0.0, 18.2, 18.2, 0.1, crown_z, 1.6);
        batch.shadow(&crown, 0.1, 195);
        if let Some(albedo) = enamel {
            batch.forge(&crown, Material::Darkened(1.0 - 0.25 * (1.0 - elev)));
            let recess = floor_quad(14.5, 14.5, crown_z + 0.04);
            let paint_floor =
                beveled_slab(0.0, 0.0, 13.5, 13.5, crown_z + 0.04, crown_z + 0.35, 0.3);
            batch.forge(&recess, finish::ABYSS);
            batch.forge(&paint_floor, Material::RoughEnamel { albedo, seed: 41 });
        } else {
            batch.forge(&crown, Material::Bronze(1.12 - 0.30 * (1.0 - elev)));
        }

        // Top hinge barrel & twin lugs
        let hinge_y = -25.0;
        let hinge_z = 4.6;
        let barrel = cylinder_segment(
            Vec3::new(-18.0, hinge_y, hinge_z),
            Vec3::new(18.0, hinge_y, hinge_z),
            2.6,
            2.6,
            10,
        );
        batch.shadow(&barrel, 3.6, 180);
        batch.forge(&barrel, Material::BluedSteel(1.15));

        // Slotted 3D bronze safety flip-hood rotating smoothly around the top hinge!
        let mut hood_local = Model::default();
        let h_hw = 23.5;
        let h_y0 = hinge_y;
        let h_y1 = 23.5;
        let z_top = 8.4;
        let wire_r = 1.45;
        // Side cheek rails
        hood_local.append(cylinder_segment(
            Vec3::new(-h_hw, h_y0, hinge_z),
            Vec3::new(-h_hw, h_y1, z_top),
            wire_r,
            wire_r,
            8,
        ));
        hood_local.append(cylinder_segment(
            Vec3::new(h_hw, h_y0, hinge_z),
            Vec3::new(h_hw, h_y1, z_top),
            wire_r,
            wire_r,
            8,
        ));
        // Front pull bail
        hood_local.append(cylinder_segment(
            Vec3::new(-h_hw, h_y1, z_top),
            Vec3::new(h_hw, h_y1, z_top),
            wire_r * 1.15,
            wire_r * 1.15,
            8,
        ));
        // 3 slatted bronze guard bars across the hand volume (leaves danger paint clearly visible!)
        for k in 0..3 {
            let y = -11.0 + (k as f32) * 12.5;
            let z = hinge_z + (z_top - hinge_z) * ((y - h_y0) / (h_y1 - h_y0));
            hood_local.append(cylinder_segment(
                Vec3::new(-h_hw, y, z),
                Vec3::new(h_hw, y, z),
                wire_r * 0.82,
                wire_r * 0.82,
                6,
            ));
        }
        // Hinge arms down to cheeks
        hood_local.append(cylinder_segment(
            Vec3::new(-h_hw, h_y1, z_top),
            Vec3::new(-h_hw, h_y1, 3.8),
            wire_r * 0.9,
            wire_r * 0.9,
            6,
        ));
        hood_local.append(cylinder_segment(
            Vec3::new(h_hw, h_y1, z_top),
            Vec3::new(h_hw, h_y1, 3.8),
            wire_r * 0.9,
            wire_r * 0.9,
            6,
        ));

        let open_angle = -self.hood.pos.clamp(0.0, 1.15) * (FRAC_PI_2 * 1.18);
        let hood_posed = rotate_around_x_hinge(&hood_local, hinge_y, hinge_z, open_angle);
        batch.shadow(&hood_posed, crown_z, 195);
        batch.forge(
            &hood_posed,
            Material::Bronze(if self.hood_open { 1.18 } else { 1.02 }),
        );
        batch.paint(ui.painter());

        let status = if self.hood_open {
            format!("ARMED · {}", self.fires)
        } else {
            format!("GUARDED · {}", self.fires)
        };
        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 24.0),
            title,
            TypeRole::Label.monospace(ui.style()),
            chrome::TEXT,
            ink::KEYLINE,
        );
        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 9.0),
            status,
            TypeRole::Annotation.monospace(ui.style()),
            if self.hood_open {
                chrome::HOT
            } else {
                chrome::MUTED
            },
            ink::KEYLINE,
        );
    }
}

pub struct Switchgear {
    guard_danger: GuardedSwitch,
    guard_love: GuardedSwitch,
    guard_brass: GuardedSwitch,
    toggle_a: bool,
    toggle_b: bool,
}

impl Default for Switchgear {
    fn default() -> Self {
        Self {
            guard_danger: GuardedSwitch::new(true),
            guard_love: GuardedSwitch {
                hood_open: true,
                hood: Spring1D::resting(1.0),
                ..GuardedSwitch::new(false)
            },
            guard_brass: GuardedSwitch::new(true),
            toggle_a: true,
            toggle_b: false,
        }
    }
}

impl Switchgear {
    pub fn guarded(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _ = ui.horizontal(|ui| {
            self.guard_danger.show(
                ui,
                water,
                "guard-danger",
                "PURGE (AUTO)",
                Some(ENAMEL_DANGER),
            );
            ui.add_space(10.0);
            self.guard_love
                .show(ui, water, "guard-love", "SEAL (HOLD)", Some(ENAMEL_LOVE));
            ui.add_space(10.0);
            self.guard_brass
                .show(ui, water, "guard-brass", "OVERRIDE", None);
        });
    }

    /// Two toggles, the second under its Lockout Grille when `locked`, and
    /// that second again at thrice size.
    pub fn yoke(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        let _ = ui.horizontal(|ui| {
            water.toggle(&Toggle::new(&mut self.toggle_a, ["LIVE", "SAFE"]).show(ui));
            ui.add_space(14.0);
            let _ = ui.add_enabled_ui(!locked, |ui| {
                water.toggle(&Toggle::new(&mut self.toggle_b, ["FLOOD", "DRAIN"]).show(ui));
            });
        });
        ui.add_space(10.0);
        let _ = ui.horizontal(|ui| {
            let _ = ui.label(chrome::eyebrow("AT THRICE SIZE"));
            let _ = ui.add_enabled_ui(!locked, |ui| {
                water.toggle(
                    &Toggle::new(&mut self.toggle_b, ["FLOOD", "DRAIN"])
                        .magnified(3.0)
                        .show(ui),
                );
            });
        });
    }
}
