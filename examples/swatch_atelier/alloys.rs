//! Tab 5: Semantic Material Expansion Lab — live 3D foundry specimens across
//! 8 candidate Poolrooms materials + live Verdigris oxidation & contrast assemblies.

use brass_foundry::{Model, Vec3};
use brass_poolrooms::{
    chrome::{self, Rail, TypeRole},
    egui::{self, Color32, Sense, pos2, vec2},
    water::Surface,
};

use super::forge::{
    ENAMEL_CAUTION, ENAMEL_DANGER, ENAMEL_LOVE, ENAMEL_OPTIMAL, ForgeBatch, Material, beveled_slab,
    cylinder_segment, cylinder_z, floor_quad, fluted_knob, paint_engraved_text, recessed_casing,
    sphere_dome, swatch_bay, tab_heading, torus_ring,
};

pub struct AlloysTab {
    exposure: f32,
    patina_age: f32,
    jewel_glow: f32,
    spin_angle: f32,
}

impl Default for AlloysTab {
    fn default() -> Self {
        Self {
            exposure: 1.0,
            patina_age: 0.62,
            jewel_glow: 0.85,
            spin_angle: 0.45,
        }
    }
}

impl AlloysTab {
    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        tab_heading(
            ui,
            "ALLOYS, PATINAS & SEMANTIC COATINGS",
            "every material shares the ONE 60° Poolrooms key light — secondary alloys earn existence only by carrying semantic meaning",
        );

        swatch_bay(
            ui,
            "01 · LIVE FOUNDRY CALIBRATION",
            "sweep exposure, verdigris patina age (stale/historical oxidation), jewel luminescence, and specimen rotation",
            |ui| {
                let _ = ui.horizontal_wrapped(|ui| {
                    let _ = ui.label(chrome::eyebrow("EXPOSURE"));
                    let r1 = Rail::new(&mut self.exposure, 0.55..=1.45)
                        .width(160.0)
                        .show(ui);
                    water.rail(&r1);
                    ui.add_space(16.0);

                    let _ = ui.label(chrome::eyebrow("VERDIGRIS AGE"));
                    let r2 = Rail::new(&mut self.patina_age, 0.0..=1.0)
                        .width(170.0)
                        .show(ui);
                    water.rail(&r2);
                    ui.add_space(16.0);

                    let _ = ui.label(chrome::eyebrow("JEWEL GLOW"));
                    let r3 = Rail::new(&mut self.jewel_glow, 0.0..=1.3)
                        .width(150.0)
                        .show(ui);
                    water.rail(&r3);
                    ui.add_space(16.0);

                    let _ = ui.label(chrome::eyebrow("KNOB PHASE"));
                    let r4 = Rail::new(
                        &mut self.spin_angle,
                        -std::f32::consts::PI..=std::f32::consts::PI,
                    )
                    .width(150.0)
                    .show(ui);
                    water.rail(&r4);
                });
            },
        );

        ui.add_space(12.0);

        // 2. 8-MATERIAL 3D SPECIMEN MATRIX
        swatch_bay(
            ui,
            "02 · EIGHT-MATERIAL SPECIMEN MATRIX (SPHERE · CYLINDER · BEVELED PLAQUE · FLUTED KNOB)",
            "live brass_foundry::compile_with + directional 60° cast shadows",
            |ui| {
                let specs: [(&str, &str, Material); 8] = [
                    (
                        "BARE BRONZE",
                        "live actuators (shipped)",
                        Material::Bronze(self.exposure),
                    ),
                    (
                        "DARKENED BRONZE",
                        "fixed casings (shipped)",
                        Material::Darkened(self.exposure),
                    ),
                    (
                        "MIRROR POLISHED",
                        "ceremonial / needles",
                        Material::Polished,
                    ),
                    (
                        "BLUED STEEL",
                        "shafts, rails, rivets",
                        Material::BluedSteel(self.exposure),
                    ),
                    (
                        "VERDIGRIS PATINA",
                        "stale / aged / historical",
                        Material::Verdigris {
                            age: self.patina_age,
                            exposure: self.exposure,
                        },
                    ),
                    (
                        "WARM BONE ENAMEL",
                        "high-contrast dial faces",
                        Material::BoneEnamel(self.exposure),
                    ),
                    (
                        "OIL-RUBBED PEWTER",
                        "quiet secondary hardware",
                        Material::Pewter(self.exposure),
                    ),
                    (
                        "DOMED JEWEL GLASS",
                        "annunciators & lenses",
                        Material::JewelGlass {
                            tint: ENAMEL_CAUTION,
                            glow: self.jewel_glow,
                        },
                    ),
                ];

                let _ = egui::Grid::new("alloy-specimen-grid")
                    .num_columns(4)
                    .spacing(vec2(12.0, 12.0))
                    .show(ui, |ui| {
                        for (idx, (name, role, mat)) in specs.into_iter().enumerate() {
                            self.show_material_card(ui, name, role, mat);
                            if idx % 4 == 3 {
                                ui.end_row();
                            }
                        }
                    });
            },
        );

        ui.add_space(12.0);

        // 3. COMPOUND CONTRAST ASSEMBLIES
        ui.columns(2, |cols| {
            swatch_bay(
                &mut cols[0],
                "03 · WHY BLUED STEEL EARNS ITS PLACE",
                "left: bronze actuator over blued-steel rail & rivets · right: monochrome bronze",
                |ui| {
                    let _ = ui.horizontal(|ui| {
                        self.show_contrast_rig(ui, Material::BluedSteel(self.exposure), "BRONZE + BLUED STEEL");
                        ui.add_space(18.0);
                        self.show_contrast_rig(ui, Material::Darkened(self.exposure), "MONOCHROME BRONZE");
                    });
                },
            );

            swatch_bay(
                &mut cols[1],
                "04 · FRESH VS OXIDIZED STALE PLAQUES & SEMANTIC ENAMELS",
                "verdigris communicates aged/cached state without text clutter · four guarded engraving enamels",
                |ui| {
                    let _ = ui.horizontal_wrapped(|ui| {
                        self.show_age_medallion(ui, 0.0, "FRESH · 0%");
                        self.show_age_medallion(ui, self.patina_age * 0.5, "AGED");
                        self.show_age_medallion(ui, self.patina_age, "STALE");
                        ui.add_space(10.0);
                        for (lbl, rgb, seed) in [
                            ("DANGER", ENAMEL_DANGER, 1),
                            ("LOVE", ENAMEL_LOVE, 2),
                            ("CAUTION", ENAMEL_CAUTION, 3),
                            ("OPTIMAL", ENAMEL_OPTIMAL, 4),
                        ] {
                            self.show_enamel_chip(ui, lbl, rgb, seed);
                        }
                    });
                },
            );
        });
    }

    fn show_material_card(&self, ui: &mut egui::Ui, name: &str, role: &str, mat: Material) {
        let _ = egui::Frame::new()
            .fill(chrome::PAGE)
            .stroke(egui::Stroke::new(1.0, chrome::EDGE))
            .corner_radius(2)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(268.0, 96.0), Sense::hover());
                let y = rect.top() + 34.0;
                let mut batch = ForgeBatch::new(pos2(rect.left() + 34.0, y));

                // 1. Sphere
                let sph = sphere_dome(0.0, 0.0, 2.0, 19.0, 19.0, 19.0, 16, 28, false);
                batch.shadow(&sph, -1.0, 185);
                batch.forge(&sph, mat);

                // 2. Horizontal turned cylinder
                let cyl = cylinder_segment(
                    Vec3::new(40.0, 0.0, 8.0),
                    Vec3::new(84.0, 0.0, 8.0),
                    12.5,
                    12.5,
                    18,
                );
                batch.shadow(&cyl, -1.0, 185);
                batch.forge(&cyl, mat);

                // 3. Beveled plaque
                let plq = beveled_slab(130.0, 0.0, 21.0, 16.0, 0.0, 5.5, 3.4);
                batch.shadow(&plq, -1.0, 185);
                batch.forge(&plq, mat);

                // 4. Fluted rotary knob
                let (knob, ptr) = fluted_knob(20.0, 2.2, 0.0, 8.5, 10, self.spin_angle);
                let knob = knob.transformed(|p| Vec3::new(p.x + 196.0, p.y, p.z), |n| n);
                let ptr = ptr.transformed(|p| Vec3::new(p.x + 196.0, p.y, p.z), |n| n);
                batch.shadow(&knob, -1.0, 185);
                batch.forge(&knob, mat);
                batch.forge(&ptr, Material::Polished);

                batch.paint(ui.painter());

                paint_engraved_text(
                    ui.painter(),
                    pos2(rect.center().x, rect.bottom() - 22.0),
                    name,
                    TypeRole::Label.monospace(ui.style()),
                    chrome::TEXT,
                    Color32::from_rgb(6, 5, 5),
                );
                paint_engraved_text(
                    ui.painter(),
                    pos2(rect.center().x, rect.bottom() - 7.0),
                    role,
                    TypeRole::Annotation.monospace(ui.style()),
                    chrome::MUTED,
                    Color32::from_rgb(6, 5, 5),
                );
            });
    }

    fn show_contrast_rig(&self, ui: &mut egui::Ui, sub_mat: Material, caption: &str) {
        let (rect, _) = ui.allocate_exact_size(vec2(256.0, 96.0), Sense::hover());
        let c = pos2(rect.center().x, rect.top() + 40.0);
        let mut batch = ForgeBatch::new(c);

        let plate = recessed_casing(112.0, 28.0, 96.0, 11.0, 0.0, 2.8, 1.4);
        let well = floor_quad(96.0, 11.0, 0.1);
        let shaft = cylinder_segment(
            Vec3::new(-94.0, 0.0, 2.2),
            Vec3::new(94.0, 0.0, 2.2),
            3.6,
            3.6,
            12,
        );
        let mut rivets = Model::default();
        for (sx, sy) in [
            (-104.0, -20.0),
            (104.0, -20.0),
            (104.0, 20.0),
            (-104.0, 20.0),
        ] {
            rivets.append(sphere_dome(sx, sy, 2.8, 2.6, 2.6, 1.8, 4, 8, true));
        }
        let carriage = beveled_slab(18.0, 0.0, 22.0, 17.0, 2.2, 8.2, 2.2);
        let boss = torus_ring(18.0, 0.0, 8.2, 8.0, 2.0, 18, 8);

        batch.shadow(&plate, -0.5, 175);
        batch.forge(&plate, Material::Darkened(self.exposure));
        batch.forge(&well, Material::Abyss);
        batch.shadow(&shaft, 0.1, 170);
        batch.forge(&shaft, sub_mat);
        batch.forge(&rivets, sub_mat);
        batch.shadow(&carriage, 0.2, 200);
        batch.forge(&carriage, Material::Bronze(self.exposure * 1.08));
        batch.forge(&boss, Material::Polished);
        batch.paint(ui.painter());

        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 10.0),
            caption,
            TypeRole::Annotation.monospace(ui.style()),
            chrome::HOT,
            Color32::from_rgb(6, 5, 5),
        );
    }

    fn show_age_medallion(&self, ui: &mut egui::Ui, age: f32, caption: &str) {
        let (rect, _) = ui.allocate_exact_size(vec2(72.0, 86.0), Sense::hover());
        let c = pos2(rect.center().x, rect.top() + 34.0);
        let mut batch = ForgeBatch::new(c);
        let disc = cylinder_z(0.0, 0.0, 0.0, 5.2, 26.0, 23.0, 24);
        let ring = torus_ring(0.0, 0.0, 5.4, 17.0, 2.0, 24, 8);
        let mat = Material::Verdigris {
            age,
            exposure: self.exposure,
        };
        batch.shadow(&disc, -0.5, 180);
        batch.forge(&disc, mat);
        batch.forge(&ring, mat);
        batch.paint(ui.painter());

        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 10.0),
            caption,
            TypeRole::Annotation.monospace(ui.style()),
            chrome::TEXT,
            Color32::from_rgb(6, 5, 5),
        );
    }

    fn show_enamel_chip(&self, ui: &mut egui::Ui, label: &str, rgb: [f32; 3], seed: u32) {
        let (rect, _) = ui.allocate_exact_size(vec2(64.0, 86.0), Sense::hover());
        let c = pos2(rect.center().x, rect.top() + 34.0);
        let mut batch = ForgeBatch::new(c);
        let outer = recessed_casing(24.0, 24.0, 17.0, 17.0, 0.0, 3.4, 1.4);
        let soot = floor_quad(17.0, 17.0, 0.12);
        let paint = beveled_slab(0.0, 0.0, 15.6, 15.6, 0.15, 1.4, 0.3);
        batch.shadow(&outer, -0.5, 180);
        batch.forge(&outer, Material::Darkened(self.exposure));
        batch.forge(&soot, Material::Abyss);
        batch.forge(&paint, Material::RoughEnamel { albedo: rgb, seed });
        batch.paint(ui.painter());

        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 10.0),
            label,
            TypeRole::Annotation.monospace(ui.style()),
            chrome::MUTED,
            Color32::from_rgb(6, 5, 5),
        );
    }
}
