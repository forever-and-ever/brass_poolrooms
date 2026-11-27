//! Tab 6: Water Laboratory (interactive submerged forcing, `LoadingRaft` & `EmptyDrain`
//! machines, live Chemistry presets/sliders, Caustic floor study) + Forged 3D Cursor Armory.

use std::f32::consts::PI;

use brass_foundry::{Model, Vec3, Vertex};
use brass_poolrooms::{
    chrome::{self, Checkbox, LabelSide, MechanismSize, Rail, TypeRole},
    egui::{self, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2},
    water::{Chemistry, Poke, Radiator, Surface},
};

use super::{
    forge::{
        ENAMEL_CAUTION, ENAMEL_DANGER, ForgeBatch, Material, cylinder_segment, cylinder_z,
        frame_dt, paint_corner_brackets, paint_engraved_text, refusal_ping, sphere_dome,
        swatch_bay, swirl_wake, tab_heading, torus_ring,
    },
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

pub struct WaterCursorsTab {
    tool_idx: usize,
    radiator_norm: Option<[f32; 2]>,
    loading_active: bool,
    forged_bouncer: bool,
    drain_active: bool,
    caustic_gain: f32,
    caustic_phase: f32,
    hovered_cursor: usize,
    active_preset: usize,
}

impl Default for WaterCursorsTab {
    fn default() -> Self {
        Self {
            tool_idx: 3,
            radiator_norm: Some([0.74, 0.50]),
            loading_active: false,
            forged_bouncer: true,
            drain_active: false,
            caustic_gain: 0.65,
            caustic_phase: 0.0,
            hovered_cursor: 0,
            active_preset: 0,
        }
    }
}

impl WaterCursorsTab {
    pub fn deactivate(water: &mut Surface) {
        water.hide_loading();
        water.hide_drain();
    }

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let dt = frame_dt(ui.ctx());
        self.caustic_phase += dt * 1.9;

        tab_heading(
            ui,
            "WATER LABORATORY, CAUSTIC STUDY & FORGED CURSOR ARMORY",
            "live GPU shallow-water chemistry & forcing bench · LoadingRaft & EmptyDrain machines · coherent 3D bronze cursors",
        );

        // 1. INTERACTIVE SUBMERGED TEST POOL + WATER MACHINES
        ui.columns(2, |cols| {
            swatch_bay(
                &mut cols[0],
                "01 · INTERACTIVE SUBMERGED TEST POOL (CLICK OR DRAG)",
                "open mosaic basin directly over the live WGPU water field · test wakes, swirls, pipe-taps, and radiators",
                |ui| {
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
                        Color32::from_rgb(6, 5, 5),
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
                                let nx = ((pos.x - pool_rect.left()) / pool_rect.width())
                                    .clamp(0.08, 0.92);
                                let ny = ((pos.y - pool_rect.top()) / pool_rect.height())
                                    .clamp(0.12, 0.88);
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
                                glow: 0.75 + 0.35 * (self.caustic_phase * 2.2).sin(),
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
                        if self.forged_bouncer {
                            paint_corner_brackets(ui.painter(), bouncer, 16.0, 4.0, true);
                        } else {
                            let _ = ui.painter().rect_stroke(
                                bouncer,
                                2.0,
                                Stroke::new(1.0, chrome::EDGE_STRONG),
                                StrokeKind::Inside,
                            );
                        }
                        paint_engraved_text(
                            ui.painter(),
                            bouncer.center(),
                            if self.forged_bouncer {
                                "FORGED BOUNCER"
                            } else {
                                "LEGACY BOUNCER"
                            },
                            TypeRole::Label.monospace(ui.style()),
                            chrome::HOT,
                            Color32::from_rgb(8, 7, 6),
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
                            if self.loading_active { "STOP RAFT" } else { "LOADING RAFT" },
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
                            if self.drain_active { "STOP DRAIN" } else { "EMPTY DRAIN" },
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
                    ui.add_space(6.0);
                    let cb = Checkbox::new(&mut self.forged_bouncer, "Use Forged Corner-Bracketed Bouncer Card (vs Legacy Flat)")
                        .label_side(LabelSide::Right)
                        .size(MechanismSize::Small)
                        .show(ui);
                    water.checkbox(&cb);
                },
            );

            // 2. LIVE CHEMISTRY BENCH + CAUSTIC PREVIEW
            swatch_bay(
                &mut cols[1],
                "02 · LIVE WATER CHEMISTRY & WAVE-CURVATURE CAUSTIC STUDY",
                "direct mutation of Surface::chemistry_mut() + preview of golden wave-convergence caustics on sunken tiles",
                |ui| {
                    let prev_preset = self.active_preset;
                    let _ = gang_switch_bar(
                        ui,
                        water,
                        "chem-presets",
                        &["CANON", "MERCURY", "LAGOON", "STORM"],
                        &mut self.active_preset,
                        true,
                    );
                    if self.active_preset != prev_preset {
                        apply_chemistry_preset(water, self.active_preset);
                    }
                    ui.add_space(8.0);

                    let mut wave_v = water.chemistry().wave_v;
                    let mut wave_damp = water.chemistry().wave_damp;
                    let mut refract_px = water.chemistry().refract_px;
                    let mut ior_spread = water.chemistry().ior_spread;
                    let mut bulge_px = water.chemistry().bulge_px;

                    let _ = egui::Grid::new("chem-sliders")
                        .num_columns(2)
                        .spacing(vec2(10.0, 4.0))
                        .show(ui, |ui| {
                            let _ = ui.label(chrome::eyebrow("WAVE SPEED"));
                            let r = Rail::new(&mut wave_v, 140.0..=580.0).width(240.0).show(ui);
                            water.rail(&r);
                            ui.end_row();

                            let _ = ui.label(chrome::eyebrow("DAMPING"));
                            let r = Rail::new(&mut wave_damp, 0.5..=6.0).width(240.0).show(ui);
                            water.rail(&r);
                            ui.end_row();

                            let _ = ui.label(chrome::eyebrow("REFRACTION"));
                            let r = Rail::new(&mut refract_px, 0.2..=3.2).width(240.0).show(ui);
                            water.rail(&r);
                            ui.end_row();

                            let _ = ui.label(chrome::eyebrow("DISPERSION"));
                            let r = Rail::new(&mut ior_spread, 0.0..=1.2).width(240.0).show(ui);
                            water.rail(&r);
                            ui.end_row();

                            let _ = ui.label(chrome::eyebrow("LIFT BULGE"));
                            let r = Rail::new(&mut bulge_px, 2.0..=22.0).width(240.0).show(ui);
                            water.rail(&r);
                            ui.end_row();
                        });
                    {
                        let chem = water.chemistry_mut();
                        chem.wave_v = wave_v;
                        chem.wave_damp = wave_damp;
                        chem.refract_px = refract_px;
                        chem.ior_spread = ior_spread;
                        chem.bulge_px = bulge_px;
                    }

                    ui.add_space(8.0);
                    let _ = ui.horizontal(|ui| {
                        let _ = ui.label(chrome::eyebrow("CAUSTIC GAIN"));
                        let r = Rail::new(&mut self.caustic_gain, 0.0..=1.2).width(190.0).show(ui);
                        water.rail(&r);
                    });
                    ui.add_space(6.0);
                    self.show_caustic_study(ui);
                },
            );
        });

        ui.add_space(12.0);

        // 3. FORGED 3D CURSOR ARMORY (1X NATIVE + 4X OPTICAL LOUPE)
        swatch_bay(
            ui,
            "03 · FORGED 3D CURSOR ARMORY (1× NATIVE SCALE + 4× OPTICAL LOUPE)",
            "extending LonginusCursor into one cohesive family of 60°-lit bronze pointers · hover any cell to inspect",
            |ui| {
                self.show_cursor_armory(ui, water);
            },
        );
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
            let t = self.caustic_phase;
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

    fn show_cursor_armory(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        type CursorBuilder = fn() -> (Model, Model, Material, Material);
        let cursors: [(&str, &str, CursorBuilder); 6] = [
            ("MACHINED STYLUS", "default pointer", build_cursor_stylus),
            (
                "LANCE OF LONGINUS",
                "fork / branch (canon)",
                build_cursor_longinus,
            ),
            ("BRONZE CALIPERS", "pane resize seam", build_cursor_calipers),
            ("MACHINED TONGS", "DragHandle grab", build_cursor_tongs),
            ("BARRED GRATE", "Lockout Grille hover", build_cursor_grate),
            (
                "PRECISION RETICLE",
                "ForgePin / canvas",
                build_cursor_reticle,
            ),
        ];

        let _ = ui.horizontal_wrapped(|ui| {
            for (idx, (name, role, builder)) in cursors.into_iter().enumerate() {
                let (card, resp) = ui.allocate_exact_size(vec2(194.0, 146.0), Sense::click());
                if resp.hovered() || resp.clicked() {
                    self.hovered_cursor = idx;
                }
                if resp.clicked() {
                    water.click(card);
                }
                chrome::shallow_tension(ui, &resp);

                let active = self.hovered_cursor == idx;
                let _ = ui.painter().rect_filled(card, 2.0, chrome::PAGE);
                let _ = ui.painter().rect_stroke(
                    card,
                    2.0,
                    Stroke::new(
                        if active { 1.4 } else { 1.0 },
                        if active { chrome::HOT } else { chrome::EDGE },
                    ),
                    StrokeKind::Inside,
                );

                let (primary, secondary, mat_a, mat_b) = builder();

                // 1x native scale at top-left
                let mut b1 =
                    ForgeBatch::with_scale(pos2(card.left() + 34.0, card.top() + 34.0), 1.0);
                b1.shadow(&primary, -1.5, 195);
                b1.shadow(&secondary, -1.5, 195);
                b1.forge(&secondary, mat_b);
                b1.forge(&primary, mat_a);
                b1.paint(ui.painter());

                // 2.6x inspection loupe at center-right
                let mut b2 =
                    ForgeBatch::with_scale(pos2(card.right() - 62.0, card.top() + 56.0), 2.55);
                b2.shadow(&primary, -1.5, 185);
                b2.shadow(&secondary, -1.5, 185);
                b2.forge(&secondary, mat_b);
                b2.forge(&primary, mat_a);
                b2.paint(ui.painter());

                paint_engraved_text(
                    ui.painter(),
                    pos2(card.left() + 34.0, card.top() + 74.0),
                    "1×",
                    TypeRole::Annotation.monospace(ui.style()),
                    chrome::MUTED,
                    Color32::from_rgb(6, 5, 5),
                );
                paint_engraved_text(
                    ui.painter(),
                    pos2(card.center().x, card.bottom() - 25.0),
                    name,
                    TypeRole::Label.monospace(ui.style()),
                    if active { chrome::HOT } else { chrome::TEXT },
                    Color32::from_rgb(6, 5, 5),
                );
                paint_engraved_text(
                    ui.painter(),
                    pos2(card.center().x, card.bottom() - 10.0),
                    role,
                    TypeRole::Annotation.monospace(ui.style()),
                    chrome::MUTED,
                    Color32::from_rgb(6, 5, 5),
                );
                ui.add_space(6.0);
            }
        });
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

fn build_cursor_stylus() -> (Model, Model, Material, Material) {
    // Faceted 3D dart/stylus with central ridge pointing to top-left (-10, -10)
    let mut blade = Model::default();
    let tip = Vec3::new(-10.0, -10.0, 2.0);
    let spine = Vec3::new(3.0, 3.0, 5.2);
    let left_wing = Vec3::new(-3.5, 11.5, 1.5);
    let right_wing = Vec3::new(11.5, -3.5, 1.5);
    let notch = Vec3::new(2.0, 2.0, 1.8);

    let add_tri = |m: &mut Model, a: Vec3, b: Vec3, c: Vec3| {
        let mut n = (b - a).cross(c - a).normalized();
        if n.z < 0.0 {
            n = Vec3::new(-n.x, -n.y, -n.z);
        }
        m.triangle(Vertex::new(a, n), Vertex::new(b, n), Vertex::new(c, n));
    };
    add_tri(&mut blade, tip, left_wing, spine);
    add_tri(&mut blade, tip, spine, right_wing);
    add_tri(&mut blade, spine, left_wing, notch);
    add_tri(&mut blade, spine, notch, right_wing);

    let grip = cylinder_segment(
        Vec3::new(2.5, 2.5, 2.4),
        Vec3::new(10.5, 10.5, 2.0),
        1.9,
        1.4,
        10,
    );
    (
        blade,
        grip,
        Material::Bronze(1.16),
        Material::BluedSteel(1.15),
    )
}

fn build_cursor_longinus() -> (Model, Model, Material, Material) {
    // Mirror-polished twin-helical bronze bident
    let mut bident = Model::default();
    let shaft = cylinder_segment(
        Vec3::new(11.0, 11.0, 2.0),
        Vec3::new(-1.0, -1.0, 2.8),
        1.4,
        1.8,
        10,
    );
    bident.append(shaft);
    let prong_l = cylinder_segment(
        Vec3::new(-1.0, -1.0, 2.8),
        Vec3::new(-11.0, -7.5, 2.4),
        1.2,
        0.35,
        8,
    );
    let prong_r = cylinder_segment(
        Vec3::new(-1.0, -1.0, 2.8),
        Vec3::new(-7.5, -11.0, 2.4),
        1.2,
        0.35,
        8,
    );
    bident.append(prong_l);
    bident.append(prong_r);
    let coil = torus_ring(1.5, 1.5, 2.8, 3.2, 0.9, 16, 6);
    (bident, coil, Material::Polished, Material::Bronze(1.15))
}

fn build_cursor_calipers() -> (Model, Model, Material, Material) {
    // Horizontal bronze dividers / resize calipers with central pivot pin
    let mut jaws = Model::default();
    jaws.append(cylinder_segment(
        Vec3::new(-12.5, 0.0, 2.4),
        Vec3::new(-3.0, -5.0, 2.8),
        0.5,
        1.6,
        8,
    ));
    jaws.append(cylinder_segment(
        Vec3::new(-12.5, 0.0, 2.4),
        Vec3::new(-3.0, 5.0, 2.8),
        0.5,
        1.6,
        8,
    ));
    jaws.append(cylinder_segment(
        Vec3::new(12.5, 0.0, 2.4),
        Vec3::new(3.0, -5.0, 2.8),
        0.5,
        1.6,
        8,
    ));
    jaws.append(cylinder_segment(
        Vec3::new(12.5, 0.0, 2.4),
        Vec3::new(3.0, 5.0, 2.8),
        0.5,
        1.6,
        8,
    ));
    jaws.append(cylinder_segment(
        Vec3::new(-3.0, 0.0, 2.6),
        Vec3::new(3.0, 0.0, 2.6),
        1.8,
        1.8,
        8,
    ));
    let pivot = cylinder_z(0.0, 0.0, 1.4, 4.6, 3.4, 2.8, 14);
    (
        jaws,
        pivot,
        Material::Bronze(1.14),
        Material::BluedSteel(1.18),
    )
}

fn build_cursor_tongs() -> (Model, Model, Material, Material) {
    // Articulated bronze grab tongs for DragHandle gestures
    let mut arms = Model::default();
    let pts_l = [
        Vec3::new(-2.0, 11.0, 2.0),
        Vec3::new(-1.0, 1.0, 2.8),
        Vec3::new(-8.5, -5.5, 2.6),
        Vec3::new(-3.5, -11.0, 2.2),
    ];
    let pts_r = [
        Vec3::new(2.0, 11.0, 2.0),
        Vec3::new(1.0, 1.0, 2.8),
        Vec3::new(8.5, -5.5, 2.6),
        Vec3::new(3.5, -11.0, 2.2),
    ];
    for w in pts_l.windows(2) {
        arms.append(cylinder_segment(w[0], w[1], 1.5, 1.2, 8));
    }
    for w in pts_r.windows(2) {
        arms.append(cylinder_segment(w[0], w[1], 1.5, 1.2, 8));
    }
    let rivet = cylinder_z(0.0, 1.0, 1.4, 4.6, 3.2, 2.6, 12);
    (
        arms,
        rivet,
        Material::Bronze(1.14),
        Material::BluedSteel(1.2),
    )
}

fn build_cursor_grate() -> (Model, Model, Material, Material) {
    // Miniature welded-wire Lockout Grate cursor
    let mut ring = torus_ring(0.0, 0.0, 2.6, 9.5, 1.6, 22, 8);
    let bar = cylinder_segment(
        Vec3::new(-7.0, -7.0, 3.2),
        Vec3::new(7.0, 7.0, 3.2),
        1.35,
        1.35,
        8,
    );
    ring.append(bar);
    let mut cage = Model::default();
    for x in [-4.2_f32, 0.0, 4.2] {
        cage.append(cylinder_segment(
            Vec3::new(x, -7.5, 2.0),
            Vec3::new(x, 7.5, 2.0),
            0.75,
            0.75,
            6,
        ));
    }
    (
        ring,
        cage,
        Material::RoughEnamel {
            albedo: ENAMEL_DANGER,
            seed: 8,
        },
        Material::Bronze(1.08),
    )
}

fn build_cursor_reticle() -> (Model, Model, Material, Material) {
    let ring = torus_ring(0.0, 0.0, 2.6, 9.8, 1.5, 24, 8);
    let mut hairlines = Model::default();
    for i in 0..4 {
        let a = (i as f32) * (PI * 0.5);
        let (s, c) = a.sin_cos();
        hairlines.append(cylinder_segment(
            Vec3::new(c * 3.2, s * 3.2, 2.4),
            Vec3::new(c * 13.0, s * 13.0, 2.4),
            0.75,
            0.75,
            6,
        ));
    }
    hairlines.append(sphere_dome(0.0, 0.0, 2.0, 1.6, 1.6, 1.6, 4, 8, true));
    (
        ring,
        hairlines,
        Material::Bronze(1.14),
        Material::BluedSteel(1.18),
    )
}
