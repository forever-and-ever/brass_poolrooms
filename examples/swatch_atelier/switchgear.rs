//! Tab 2: Guarded Safety Switch ("Molotov Cover"), Bat-Handle Toggle Levers,
//! Drop-Shutter Louvered Rack, Notched Barrel Drum, and Dual-Carriage Colliding Rail.

use std::f32::consts::FRAC_PI_2;

use brass_foundry::{Model, Vec3};
use brass_poolrooms::{
    chrome::{self, Checkbox, LabelSide, MechanismSize, TypeRole},
    egui::{self, Color32, Rect, Sense, pos2, vec2},
    water::{Poke, Surface},
};

use super::forge::{
    ENAMEL_CAUTION, ENAMEL_DANGER, ENAMEL_LOVE, ENAMEL_OPTIMAL, ForgeBatch, Material,
    RefusalShudder, Spring1D, beveled_slab, cylinder_segment, cylinder_z, floor_quad, frame_dt,
    paint_engraved_text, recessed_casing, refusal_ping, rotate_around_x_hinge, sphere_dome,
    swatch_bay, tab_heading, torus_ring,
};

/// Compact reusable 3D Bat-Handle Aviation Toggle Switch (also used in Atelier header for WET/DRY).
pub fn compact_bat_toggle(
    ui: &mut egui::Ui,
    water: &mut Surface,
    id: impl egui::AsIdSalt,
    on: &mut bool,
    label_up: &str,
    label_down: &str,
    steel_collar: bool,
) -> bool {
    let egui_id = ui.make_persistent_id(id);
    let mut tilt: Spring1D = ui
        .ctx()
        .data_mut(|d| d.get_temp(egui_id))
        .unwrap_or_else(|| Spring1D::resting(if *on { -1.0 } else { 1.0 }));

    let (rect, response) = ui.allocate_exact_size(vec2(86.0, 38.0), Sense::click_and_drag());
    let mut changed = false;

    if response.dragged() {
        let dy = response.drag_delta().y;
        tilt.pos = (tilt.pos + dy * 0.09).clamp(-1.15, 1.15);
        tilt.vel = 0.0;
        let next = tilt.pos < 0.0;
        if next != *on {
            *on = next;
            changed = true;
            tilt.vel = if *on { -9.0 } else { 9.0 };
        }
    } else if response.clicked() {
        *on = !*on;
        changed = true;
        tilt.vel = if *on { -10.5 } else { 10.5 };
    }

    if changed {
        water.lever(rect, if *on { -1.0 } else { 1.0 });
    }

    let dt = frame_dt(ui.ctx());
    tilt.target = if *on { -1.0 } else { 1.0 };
    if !response.dragged() && tilt.step(dt, 34.0, 0.48) {
        ui.ctx().request_repaint();
    }
    let _ = ui.ctx().data_mut(|d| d.insert_temp(egui_id, tilt));
    chrome::shallow_tension(ui, &response);

    let angle = tilt.pos.clamp(-1.18, 1.18) * 0.68;
    let pivot = pos2(rect.left() + 20.0, rect.center().y);
    let mut batch = ForgeBatch::new(pivot);

    let collar_mat = if steel_collar {
        Material::BluedSteel(1.1)
    } else {
        Material::Darkened(1.08)
    };
    let plate = beveled_slab(0.0, 0.0, 14.0, 16.0, 0.0, 2.0, 1.1);
    let slot = floor_quad(4.2, 9.5, 2.05);
    let collar = torus_ring(0.0, 0.0, 2.4, 7.6, 1.9, 18, 8);
    batch.shadow(&plate, -0.5, 165);
    batch.forge(&plate, Material::Darkened(1.0));
    batch.forge(&slot, Material::Abyss);
    batch.forge(&collar, collar_mat);

    // Tapered turned bronze bat-handle + spherical ball tip tilting in the y-z plane
    let len = 13.5;
    let tip = Vec3::new(0.0, angle.sin() * len, 2.4 + angle.cos() * len);
    let shaft = cylinder_segment(Vec3::new(0.0, 0.0, 2.2), tip, 1.8, 3.3, 12);
    let ball = sphere_dome(tip.x, tip.y, tip.z, 4.1, 4.1, 4.1, 6, 12, false);
    batch.shadow(&shaft, 2.05, 195);
    batch.shadow(&ball, 2.05, 195);
    batch.forge(&shaft, Material::Bronze(1.12));
    batch.forge(&ball, Material::Polished);
    batch.paint(ui.painter());

    let label_x = rect.left() + 60.0;
    paint_engraved_text(
        ui.painter(),
        pos2(label_x, rect.center().y - 8.5),
        label_up,
        TypeRole::Annotation.monospace(ui.style()),
        if *on { chrome::HOT } else { chrome::MUTED },
        Color32::from_rgb(8, 7, 6),
    );
    paint_engraved_text(
        ui.painter(),
        pos2(label_x, rect.center().y + 8.5),
        label_down,
        TypeRole::Annotation.monospace(ui.style()),
        if *on { chrome::MUTED } else { chrome::HOT },
        Color32::from_rgb(8, 7, 6),
    );
    changed
}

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
        let casing = recessed_casing(27.0, 27.0, 21.0, 21.0, 0.0, 3.6, 1.4);
        let well = floor_quad(21.0, 21.0, 0.1);
        batch.shadow(&casing, -0.6, 185);
        batch.forge(&casing, Material::Darkened(1.06));
        batch.forge(&well, Material::Abyss);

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
            batch.forge(&recess, Material::Abyss);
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
            Color32::from_rgb(8, 7, 6),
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
            Color32::from_rgb(8, 7, 6),
        );
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "swatch bench holds independent interactive toggles for five switchgear mechanisms"
)]
pub struct SwitchgearTab {
    guard_danger: GuardedSwitch,
    guard_love: GuardedSwitch,
    guard_brass: GuardedSwitch,
    bat_a: bool,
    bat_b: bool,
    bat_tri: i8, // -1, 0, +1
    bat_tri_spring: Spring1D,
    shutter_open: bool,
    shutter_spring: Spring1D,
    shutter_selected: usize,
    drum_index: usize,
    drum_pos: Spring1D,
    dual_min: f32,
    dual_max: f32,
    dual_push_through: bool,
    dual_bump_shudder: RefusalShudder,
    dual_bumper_flash: f32,
}

impl Default for SwitchgearTab {
    fn default() -> Self {
        Self {
            guard_danger: GuardedSwitch::new(true),
            guard_love: GuardedSwitch {
                hood_open: true,
                hood: Spring1D::resting(1.0),
                ..GuardedSwitch::new(false)
            },
            guard_brass: GuardedSwitch::new(true),
            bat_a: true,
            bat_b: false,
            bat_tri: 0,
            bat_tri_spring: Spring1D::resting(0.0),
            shutter_open: true,
            shutter_spring: Spring1D::resting(1.0),
            shutter_selected: 1,
            drum_index: 2,
            drum_pos: Spring1D::resting(2.0),
            dual_min: 0.28,
            dual_max: 0.68,
            dual_push_through: false,
            dual_bump_shudder: RefusalShudder::default(),
            dual_bumper_flash: 0.0,
        }
    }
}

const SHUTTER_ITEMS: [&str; 6] = [
    "01 · BASALT FLOOR",
    "02 · BRASS MANIFOLD",
    "03 · LEAD-SCREW CONDUIT",
    "04 · CAUSTIC BASIN",
    "05 · VERNIER CHAMBER",
    "06 · DEEP RESERVE",
];

const DRUM_ITEMS: [&str; 6] = [
    "LINEAR",
    "LOGARITHMIC",
    "EXPONENTIAL",
    "STEPPED",
    "HARMONIC",
    "DAMPED",
];

impl SwitchgearTab {
    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        tab_heading(
            ui,
            "SWITCHGEAR · SAFETY COVERS, BAT-HANDLES, SHUTTERS & COLLIDING RAILS",
            "charismatic mechanical rituals with true over-center bi-stability, hinged flip-guards, and sprung bumper collisions",
        );

        ui.columns(2, |cols| {
            // 1. GUARDED SAFETY SWITCHES ("MOLOTOV COVERS")
            swatch_bay(
                &mut cols[0],
                "01 · GUARDED SAFETY SWITCHES (MOLOTOV FLIP-COVERS)",
                "click to flip the spring-loaded wire hood 90° -> strike the recessed plunger -> fires a seismic thwack",
                |ui| {
                    let _ = ui.horizontal(|ui| {
                        self.guard_danger.show(
                            ui,
                            water,
                            "guard-danger",
                            "PURGE (AUTO)",
                            Some(ENAMEL_DANGER),
                        );
                        ui.add_space(10.0);
                        self.guard_love.show(
                            ui,
                            water,
                            "guard-love",
                            "SEAL (HOLD)",
                            Some(ENAMEL_LOVE),
                        );
                        ui.add_space(10.0);
                        self.guard_brass.show(
                            ui,
                            water,
                            "guard-brass",
                            "OVERRIDE",
                            None,
                        );
                    });
                },
            );

            // 2. BAT-HANDLE AVIATION TOGGLES (2-POS & 3-POS)
            swatch_bay(
                &mut cols[1],
                "02 · BAT-HANDLE TOGGLE LEVERS (OVER-CENTER SNAP)",
                "click OR drag across top-dead-center · tapered bronze bat-levers with blued-steel collars",
                |ui| {
                    let _ = ui.horizontal(|ui| {
                        let _ = compact_bat_toggle(
                            ui,
                            water,
                            "bat-a",
                            &mut self.bat_a,
                            "LIVE",
                            "SAFE",
                            true,
                        );
                        ui.add_space(14.0);
                        let _ = compact_bat_toggle(
                            ui,
                            water,
                            "bat-b",
                            &mut self.bat_b,
                            "FLOOD",
                            "DRAIN",
                            false,
                        );
                        ui.add_space(18.0);
                        self.show_tri_bat(ui, water);
                    });
                    ui.add_space(12.0);
                    let _ = ui.label(chrome::muted(
                        "Reserves high physical drama for consequential master modes — distinct from recessed Checkbox.",
                    ));
                },
            );
        });

        ui.add_space(12.0);

        ui.columns(2, |cols| {
            // 3. DROP-SHUTTER LOUVERED RACK (DROPDOWN REPLACEMENT)
            swatch_bay(
                &mut cols[0],
                "03 · DROP-SHUTTER LOUVERED RACK (RETIRING COMBOBOX)",
                "unhook the latched brass header to cascade engraved bronze slats downward over the pool",
                |ui| {
                    self.show_drop_shutter(ui, water);
                },
            );

            // 4. NOTCHED BARREL DRUM (3-FACET CYLINDRICAL ENUM SELECTOR)
            swatch_bay(
                &mut cols[1],
                "04 · NOTCHED BARREL DRUM (3-FACET CYLINDRICAL SELECTOR)",
                "scroll or drag vertically to index through discrete curved cylindrical bronze facets",
                |ui| {
                    self.show_barrel_drum(ui, water);
                },
            );
        });

        ui.add_space(12.0);

        // 5. DUAL-CARRIAGE COLLIDING RAIL (RANGE TRANSPORT)
        swatch_bay(
            ui,
            "05 · DUAL-CARRIAGE COLLIDING RAIL (SPRUNG BUMPER RANGE TRANSPORT)",
            "opposing prismatic bronze carriages with twin linkages · drag MIN into MAX to trigger physical bumper collision",
            |ui| {
                let _ = ui.horizontal(|ui| {
                    let c = Checkbox::new(
                        &mut self.dual_push_through,
                        "Push-Through Coupling (railcars push each other instead of bouncing)",
                    )
                    .label_side(LabelSide::Right)
                    .size(MechanismSize::Small)
                    .show(ui);
                    water.checkbox(&c);
                });
                ui.add_space(8.0);
                self.show_dual_rail(ui, water);
            },
        );
    }

    fn show_tri_bat(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let (rect, resp) = ui.allocate_exact_size(vec2(118.0, 56.0), Sense::click_and_drag());
        let mut changed = false;
        if resp.clicked() {
            self.bat_tri = match self.bat_tri {
                -1 => 0,
                0 => 1,
                _ => -1,
            };
            changed = true;
            self.bat_tri_spring.vel += f32::from(self.bat_tri) * 7.5;
        } else if resp.dragged() {
            let dy = resp.drag_delta().y;
            self.bat_tri_spring.pos = (self.bat_tri_spring.pos + dy * 0.05).clamp(-1.15, 1.15);
            let snapped = if self.bat_tri_spring.pos < -0.45 {
                -1
            } else {
                i8::from(self.bat_tri_spring.pos > 0.45)
            };
            if snapped != self.bat_tri {
                self.bat_tri = snapped;
                changed = true;
            }
        }
        if changed {
            water.lever(rect, f32::from(self.bat_tri));
        }

        let dt = frame_dt(ui.ctx());
        self.bat_tri_spring.target = f32::from(self.bat_tri);
        if !resp.dragged() && self.bat_tri_spring.step(dt, 32.0, 0.54) {
            ui.ctx().request_repaint();
        }
        chrome::shallow_tension(ui, &resp);

        let angle = self.bat_tri_spring.pos.clamp(-1.2, 1.2) * 0.72;
        let pivot = pos2(rect.left() + 24.0, rect.center().y);
        let mut batch = ForgeBatch::new(pivot);
        let base = beveled_slab(0.0, 0.0, 16.0, 22.0, 0.0, 2.2, 1.2);
        let slot = floor_quad(4.5, 13.0, 2.25);
        let collar = torus_ring(0.0, 0.0, 2.6, 8.6, 2.1, 18, 8);
        batch.shadow(&base, -0.5, 165);
        batch.forge(&base, Material::Darkened(1.04));
        batch.forge(&slot, Material::Abyss);
        batch.forge(&collar, Material::BluedSteel(1.15));

        let len = 16.0;
        let tip = Vec3::new(0.0, angle.sin() * len, 2.6 + angle.cos() * len);
        let shaft = cylinder_segment(Vec3::new(0.0, 0.0, 2.4), tip, 2.0, 3.6, 12);
        let ball = sphere_dome(tip.x, tip.y, tip.z, 4.4, 4.4, 4.4, 6, 12, false);
        batch.shadow(&shaft, 2.25, 195);
        batch.shadow(&ball, 2.25, 195);
        batch.forge(&shaft, Material::Bronze(1.14));
        batch.forge(&ball, Material::Polished);
        batch.paint(ui.painter());

        let lx = rect.left() + 78.0;
        for (idx, (lbl, dy)) in [("HIGH", -16.0), ("CENTER", 0.0), ("LOW", 16.0)]
            .into_iter()
            .enumerate()
        {
            let target_state = (idx as i8) - 1;
            paint_engraved_text(
                ui.painter(),
                pos2(lx, rect.center().y + dy),
                lbl,
                TypeRole::Annotation.monospace(ui.style()),
                if self.bat_tri == target_state {
                    chrome::HOT
                } else {
                    chrome::MUTED
                },
                Color32::from_rgb(8, 7, 6),
            );
        }
    }

    fn show_drop_shutter(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let width = ui.available_width().min(340.0);
        let header_h = 32.0;
        let slat_h = 26.0;
        let dt = frame_dt(ui.ctx());
        self.shutter_spring.target = if self.shutter_open { 1.0 } else { 0.0 };
        if self.shutter_spring.step(dt, 22.0, 0.68) {
            ui.ctx().request_repaint();
        }
        let open_t = self.shutter_spring.pos.clamp(0.0, 1.08);
        let total_h = header_h + open_t * (SHUTTER_ITEMS.len() as f32 * slat_h + 6.0);

        let (area, _) = ui.allocate_exact_size(vec2(width, total_h.max(header_h)), Sense::hover());
        let header_rect = Rect::from_min_size(area.min, vec2(width, header_h));
        let header_resp = ui.interact(
            header_rect,
            ui.make_persistent_id("shutter-head"),
            Sense::click(),
        );
        if header_resp.clicked() {
            self.shutter_open = !self.shutter_open;
            water.poke(
                header_rect,
                Poke::slide(2.2, if self.shutter_open { 24.0 } else { -20.0 }),
            );
        }
        chrome::tension(ui, &header_resp);

        // Paint cascading 3D slats beneath header while open
        if open_t > 0.02 {
            for (i, item) in SHUTTER_ITEMS.iter().enumerate() {
                let y = header_rect.bottom() + 2.0 + (i as f32) * slat_h * open_t;
                let slat_rect = Rect::from_min_size(
                    pos2(area.left() + 6.0, y),
                    vec2(width - 12.0, slat_h - 2.0),
                );
                let sresp = ui.interact(
                    slat_rect,
                    ui.make_persistent_id(("shutter-slat", i)),
                    Sense::click(),
                );
                if sresp.clicked() {
                    self.shutter_selected = i;
                    self.shutter_open = false;
                    water.poke(slat_rect, Poke::basin(2.4));
                }
                let is_sel = i == self.shutter_selected;
                let hw = slat_rect.width() * 0.5;
                let hh = slat_rect.height() * 0.5;
                let mut sb = ForgeBatch::new(slat_rect.center());
                let z_top = if is_sel { 3.2 } else { 2.4 };
                let slat = beveled_slab(0.0, 0.0, hw, hh, 0.2, z_top, 0.9);
                sb.shadow(&slat, -1.0, 185);
                sb.forge(
                    &slat,
                    if is_sel {
                        Material::Bronze(1.1)
                    } else if sresp.hovered() {
                        Material::Darkened(1.22)
                    } else {
                        Material::Darkened(0.98)
                    },
                );
                sb.paint(ui.painter());
                paint_engraved_text(
                    ui.painter(),
                    slat_rect.center(),
                    *item,
                    TypeRole::Label.monospace(ui.style()),
                    if is_sel || sresp.hovered() {
                        chrome::HOT
                    } else {
                        chrome::TEXT
                    },
                    Color32::from_rgb(8, 7, 6),
                );
            }
        }

        // Paint latched brass header bar on top
        let mut hb = ForgeBatch::new(header_rect.center());
        let hw = header_rect.width() * 0.5;
        let hh = header_rect.height() * 0.5;
        let bar = beveled_slab(0.0, 0.0, hw, hh, 0.0, 3.4, 1.3);
        let latch = cylinder_z(hw - 16.0, 0.0, 3.0, 5.2, 4.6, 3.8, 12);
        hb.shadow(&bar, -0.5, 175);
        hb.forge(
            &bar,
            Material::Bronze(if header_resp.hovered() { 1.14 } else { 1.0 }),
        );
        hb.forge(&latch, Material::BluedSteel(1.15));
        hb.paint(ui.painter());

        paint_engraved_text(
            ui.painter(),
            pos2(header_rect.center().x - 10.0, header_rect.center().y),
            SHUTTER_ITEMS[self.shutter_selected],
            TypeRole::Label.monospace(ui.style()),
            chrome::TEXT,
            Color32::from_rgb(10, 9, 8),
        );
    }

    fn show_barrel_drum(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let width = ui.available_width().min(300.0);
        let height = 96.0;
        let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());

        let count = DRUM_ITEMS.len() as i32;
        let mut stepped = 0_i32;
        if resp.hovered() {
            let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll_y.abs() > 4.0 {
                stepped = if scroll_y > 0.0 { -1 } else { 1 };
            }
        }
        if resp.dragged() {
            let dy = resp.drag_delta().y;
            self.drum_pos.pos -= dy * 0.035;
            self.drum_pos.vel = 0.0;
            let nearest = self.drum_pos.pos.round() as i32;
            let wrapped = nearest.rem_euclid(count) as usize;
            if wrapped != self.drum_index {
                self.drum_index = wrapped;
                water.poke(rect, Poke::drag(1.4, -dy * 1.5));
            }
        }
        if resp.clicked() {
            stepped = 1;
        }
        if stepped != 0 {
            self.drum_index = (self.drum_index as i32 + stepped).rem_euclid(count) as usize;
            self.drum_pos.target += stepped as f32;
            water.poke(rect, Poke::drag(1.6, (stepped as f32) * 14.0));
        } else if !resp.dragged() {
            self.drum_pos.target = self.drum_pos.pos.round();
        }

        let dt = frame_dt(ui.ctx());
        if !resp.dragged() && self.drum_pos.step(dt, 28.0, 0.62) {
            ui.ctx().request_repaint();
        }
        chrome::shallow_tension(ui, &resp);

        let hw = width * 0.5;
        let hh = height * 0.5;
        let mut batch = ForgeBatch::new(rect.center());
        let casing = recessed_casing(hw, hh, hw - 18.0, hh - 8.0, 0.0, 3.2, 1.4);
        let well = floor_quad(hw - 18.0, hh - 8.0, 0.08);
        batch.shadow(&casing, -0.5, 170);
        batch.forge(&casing, Material::Darkened(1.04));
        batch.forge(&well, Material::Abyss);

        // 3D cylindrical drum body running horizontally between twin brass end-caps
        let drum_hw = hw - 22.0;
        let drum_r = hh - 11.0;
        let segs = 18;
        let mut drum = Model::default();
        for s in 0..segs {
            let a0 = -FRAC_PI_2 + std::f32::consts::PI * (s as f32) / (segs as f32);
            let a1 = -FRAC_PI_2 + std::f32::consts::PI * ((s + 1) as f32) / (segs as f32);
            let (s0, c0) = a0.sin_cos();
            let (s1, c1) = a1.sin_cos();
            let n0 = Vec3::new(0.0, s0, c0).normalized();
            let n1 = Vec3::new(0.0, s1, c1).normalized();
            let p0l = Vec3::new(-drum_hw, drum_r * s0, 1.0 + drum_r * 0.36 * c0);
            let p0r = Vec3::new(drum_hw, drum_r * s0, 1.0 + drum_r * 0.36 * c0);
            let p1r = Vec3::new(drum_hw, drum_r * s1, 1.0 + drum_r * 0.36 * c1);
            let p1l = Vec3::new(-drum_hw, drum_r * s1, 1.0 + drum_r * 0.36 * c1);
            drum.quad([
                brass_foundry::Vertex::new(p0l, n0),
                brass_foundry::Vertex::new(p0r, n0),
                brass_foundry::Vertex::new(p1r, n1),
                brass_foundry::Vertex::new(p1l, n1),
            ]);
        }
        batch.forge(&drum, Material::Bronze(0.94));

        // Reading-head brass index pointers at left & right cheek walls
        let ptr_l = beveled_slab(-(hw - 12.0), 0.0, 6.0, 2.2, 3.2, 5.2, 0.7);
        let ptr_r = beveled_slab(hw - 12.0, 0.0, 6.0, 2.2, 3.2, 5.2, 0.7);
        batch.shadow(&ptr_l, 3.2, 180);
        batch.shadow(&ptr_r, 3.2, 180);
        batch.forge(&ptr_l, Material::Polished);
        batch.forge(&ptr_r, Material::Polished);
        batch.paint(ui.painter());

        // Project 3 visible curved facets onto the drum face
        let base_idx = self.drum_pos.pos.floor() as i32;
        let frac = self.drum_pos.pos - (base_idx as f32);
        for offset in -1..=2 {
            let rel = (offset as f32) - frac;
            let theta = rel * 0.68;
            if theta.abs() > 1.25 {
                continue;
            }
            let y_off = theta.sin() * (drum_r * 0.85);
            let clarity = theta.cos().max(0.0);
            let idx = (base_idx + offset).rem_euclid(count) as usize;
            let ink = if rel.abs() < 0.35 {
                chrome::HOT
            } else {
                Color32::from_rgba_unmultiplied(
                    210,
                    198,
                    174,
                    (clarity * 210.0).clamp(40.0, 220.0) as u8,
                )
            };
            paint_engraved_text(
                ui.painter(),
                rect.center() + vec2(0.0, y_off),
                DRUM_ITEMS[idx],
                TypeRole::Label.monospace(ui.style()),
                ink,
                Color32::from_rgba_unmultiplied(8, 7, 6, (clarity * 230.0) as u8),
            );
        }
    }

    fn show_dual_rail(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let width = ui.available_width().min(760.0);
        let height = 56.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());

        let dt = frame_dt(ui.ctx());
        let (shud_dx, shud_active) = self.dual_bump_shudder.offset(dt);
        if self.dual_bumper_flash > 0.0 {
            self.dual_bumper_flash = (self.dual_bumper_flash - dt * 4.0).max(0.0);
            ui.ctx().request_repaint();
        }
        if shud_active {
            ui.ctx().request_repaint();
        }

        let track_left = rect.left() + 34.0;
        let track_right = rect.right() - 34.0;
        let track_span = (track_right - track_left).max(80.0);
        let min_gap = 36.0 / track_span;

        let x_min = track_left + self.dual_min * track_span;
        let x_max = track_left + self.dual_max * track_span;
        let r_min = Rect::from_center_size(pos2(x_min, rect.center().y), vec2(26.0, 36.0));
        let r_max = Rect::from_center_size(pos2(x_max, rect.center().y), vec2(26.0, 36.0));

        let resp_min = ui.interact(r_min, ui.make_persistent_id("dual-min"), Sense::drag());
        let resp_max = ui.interact(r_max, ui.make_persistent_id("dual-max"), Sense::drag());

        if resp_min.dragged() {
            let delta = resp_min.drag_delta().x;
            let candidate = ((x_min + delta - track_left) / track_span).clamp(0.0, 1.0 - min_gap);
            if candidate > self.dual_max - min_gap {
                if self.dual_push_through {
                    self.dual_max = (candidate + min_gap).min(1.0);
                    self.dual_min = self.dual_max - min_gap;
                } else {
                    self.dual_min = (self.dual_max - min_gap).max(0.0);
                    if delta > 0.6 {
                        self.dual_bump_shudder.trigger();
                        self.dual_bumper_flash = 1.0;
                        refusal_ping(water, r_min.union(r_max));
                    }
                }
            } else {
                self.dual_min = candidate;
            }
            if delta.abs() > 0.25 {
                water.poke(r_min, Poke::slide(1.4, delta * 2.5));
            }
        }
        if resp_max.dragged() {
            let delta = resp_max.drag_delta().x;
            let candidate = ((x_max + delta - track_left) / track_span).clamp(min_gap, 1.0);
            if candidate < self.dual_min + min_gap {
                if self.dual_push_through {
                    self.dual_min = (candidate - min_gap).max(0.0);
                    self.dual_max = self.dual_min + min_gap;
                } else {
                    self.dual_max = (self.dual_min + min_gap).min(1.0);
                    if delta < -0.6 {
                        self.dual_bump_shudder.trigger();
                        self.dual_bumper_flash = 1.0;
                        refusal_ping(water, r_min.union(r_max));
                    }
                }
            } else {
                self.dual_max = candidate;
            }
            if delta.abs() > 0.25 {
                water.poke(r_max, Poke::slide(1.4, delta * 2.5));
            }
        }

        chrome::tension(ui, &resp_min);
        chrome::tension(ui, &resp_max);

        let hw = width * 0.5;
        let hh = 21.0;
        let mut batch = ForgeBatch::new(rect.center() + vec2(shud_dx, 0.0));
        let casing = recessed_casing(hw, hh, hw - 18.0, 7.5, 0.0, 2.6, 1.2);
        let slot = floor_quad(hw - 18.0, 7.5, 0.08);
        batch.shadow(&casing, -0.5, 175);
        batch.forge(&casing, Material::Darkened(1.04));
        batch.forge(&slot, Material::Abyss);

        // Twin blued-steel guide rods inside the slot
        let rod_hw = hw - 20.0;
        let rod_top = cylinder_segment(
            Vec3::new(-rod_hw, -3.5, 1.2),
            Vec3::new(rod_hw, -3.5, 1.2),
            1.1,
            1.1,
            8,
        );
        let rod_bot = cylinder_segment(
            Vec3::new(-rod_hw, 3.5, 1.2),
            Vec3::new(rod_hw, 3.5, 1.2),
            1.1,
            1.1,
            8,
        );
        batch.forge(&rod_top, Material::BluedSteel(1.1));
        batch.forge(&rod_bot, Material::BluedSteel(1.1));

        // Highlighted active span bar between MIN and MAX carriages
        let lx_min = x_min - rect.center().x;
        let lx_max = x_max - rect.center().x;
        let span_mid = f32::midpoint(lx_min, lx_max);
        let span_hw = ((lx_max - lx_min) * 0.5).max(1.0);
        let span_bar = beveled_slab(span_mid, 0.0, span_hw, 2.6, 1.2, 2.2, 0.5);
        batch.forge(
            &span_bar,
            Material::RoughEnamel {
                albedo: if self.dual_bumper_flash > 0.1 {
                    ENAMEL_DANGER
                } else {
                    ENAMEL_OPTIMAL
                },
                seed: 12,
            },
        );

        // Opposing prismatic bronze carriages with brass collision bumper studs on facing sides
        for (cx, is_min, hovered) in [
            (lx_min, true, resp_min.hovered() || resp_min.dragged()),
            (lx_max, false, resp_max.hovered() || resp_max.dragged()),
        ] {
            let body = beveled_slab(cx, 0.0, 11.5, 15.0, 1.5, 6.0, 1.8);
            let grip = beveled_slab(cx, 0.0, 4.0, 11.0, 6.0, 7.2, 0.8);
            let bumper_x = cx + if is_min { 12.2 } else { -12.2 };
            let bumper = sphere_dome(bumper_x, 0.0, 3.6, 2.2, 3.8, 2.4, 4, 8, false);
            batch.shadow(&body, 1.0, 195);
            batch.forge(&body, Material::Bronze(if hovered { 1.18 } else { 1.02 }));
            batch.forge(&grip, Material::Darkened(1.1));
            batch.forge(
                &bumper,
                if self.dual_bumper_flash > 0.1 {
                    Material::RoughEnamel {
                        albedo: ENAMEL_CAUTION,
                        seed: 9,
                    }
                } else {
                    Material::BluedSteel(1.2)
                },
            );
        }
        batch.paint(ui.painter());

        let _ = ui.label(chrome::muted(format!(
            "SPAN: {:>5.1}% .. {:>5.1}%  (width {:>4.1}%)",
            self.dual_min * 100.0,
            self.dual_max * 100.0,
            (self.dual_max - self.dual_min) * 100.0,
        )));
    }
}
