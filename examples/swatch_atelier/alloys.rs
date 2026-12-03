//! The material table on stock forms: every finish as a specimen, the
//! blued-steel contrast rig, verdigris by age, and the enamels that carry
//! meaning.

use std::f32::consts::PI;

use brass_foundry::{Model, Vec3};
use brass_poolrooms::{
    chrome::{self, TypeRole},
    egui::{self, Sense, pos2, vec2},
    water::Surface,
};

use super::apparatus::variable;
use super::forge::{
    ForgeBatch, Liner, beveled_slab, cylinder_segment, cylinder_z, fluted_knob,
    paint_engraved_text, sphere_dome, torus_ring,
};
use super::materials::{ENAMEL_CAUTION, ENAMEL_DANGER, ENAMEL_LOVE, ENAMEL_OPTIMAL, Material, ink};

pub struct Finishes {
    exposure: f32,
    patina_age: f32,
    jewel_glow: f32,
    spin_angle: f32,
}

impl Default for Finishes {
    fn default() -> Self {
        Self {
            exposure: 1.0,
            patina_age: 0.62,
            jewel_glow: 0.85,
            spin_angle: 0.45,
        }
    }
}

/// The exposure the table's finishes are forged at when nothing sweeps it.
const EXPOSURE: f32 = 1.0;

impl Finishes {
    /// The two variables every sheet of the page follows.
    pub fn register(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        variable(
            ui,
            water,
            "EXPOSURE",
            &mut self.exposure,
            0.55..=1.45,
            EXPOSURE,
        );
        variable(ui, water, "TURN", &mut self.spin_angle, -PI..=PI, 0.45);
    }

    /// Every finish of the table on the four stock forms, over the variable
    /// each of the two parametric finishes owns.
    pub fn specimens(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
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

        // As many cards abreast as the page has room for.
        const CARD: f32 = 290.0;
        const GAP: f32 = 12.0;
        let abreast = (((ui.available_width() + GAP) / (CARD + GAP)) as usize).max(1);
        for row in specs.chunks(abreast) {
            let _ = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for &(name, role, mat) in row {
                    self.show_material_card(ui, name, role, mat);
                }
            });
            ui.add_space(GAP - ui.spacing().item_spacing.y);
        }
        ui.add_space(8.0);
        variable(
            ui,
            water,
            "VERDIGRIS AGE",
            &mut self.patina_age,
            0.0..=1.0,
            0.62,
        );
        variable(
            ui,
            water,
            "JEWEL GLOW",
            &mut self.jewel_glow,
            0.0..=1.3,
            0.85,
        );
    }

    pub fn blued_steel(&mut self, ui: &mut egui::Ui) {
        let _ = ui.horizontal_wrapped(|ui| {
            self.show_contrast_rig(
                ui,
                Material::BluedSteel(self.exposure),
                "BRONZE + BLUED STEEL",
            );
            ui.add_space(18.0);
            self.show_contrast_rig(ui, Material::Darkened(self.exposure), "MONOCHROME BRONZE");
        });
    }

    /// Verdigris from fresh to wholly oxidised, in quarters.
    pub fn patina(&mut self, ui: &mut egui::Ui) {
        let _ = ui.horizontal_wrapped(|ui| {
            for (age, caption) in [
                (0.0, "FRESH · 0%"),
                (0.25, "25%"),
                (0.5, "50%"),
                (0.75, "75%"),
                (1.0, "STALE · 100%"),
            ] {
                self.show_age_medallion(ui, age, caption);
            }
        });
    }

    /// The four enamels that carry meaning.
    pub fn enamels(&mut self, ui: &mut egui::Ui) {
        let _ = ui.horizontal_wrapped(|ui| {
            for (lbl, rgb, seed) in [
                ("DANGER", ENAMEL_DANGER, 1),
                ("LOVE", ENAMEL_LOVE, 2),
                ("CAUTION", ENAMEL_CAUTION, 3),
                ("OPTIMAL", ENAMEL_OPTIMAL, 4),
            ] {
                self.show_enamel_chip(ui, lbl, rgb, seed);
            }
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
                    ink::KEYLINE,
                );
                paint_engraved_text(
                    ui.painter(),
                    pos2(rect.center().x, rect.bottom() - 7.0),
                    role,
                    TypeRole::Annotation.monospace(ui.style()),
                    chrome::MUTED,
                    ink::KEYLINE,
                );
            });
    }

    fn show_contrast_rig(&self, ui: &mut egui::Ui, sub_mat: Material, caption: &str) {
        let (rect, _) = ui.allocate_exact_size(vec2(256.0, 96.0), Sense::hover());
        let c = pos2(rect.center().x, rect.top() + 40.0);
        let mut batch = ForgeBatch::new(c);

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

        Liner::lining([112.0, 28.0]).faced(
            &mut batch,
            [96.0, 11.0],
            Material::Darkened(self.exposure),
        );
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
            ink::KEYLINE,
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
            ink::KEYLINE,
        );
    }

    fn show_enamel_chip(&self, ui: &mut egui::Ui, label: &str, rgb: [f32; 3], seed: u32) {
        let (rect, _) = ui.allocate_exact_size(vec2(64.0, 86.0), Sense::hover());
        let c = pos2(rect.center().x, rect.top() + 34.0);
        let mut batch = ForgeBatch::new(c);
        let paint = beveled_slab(0.0, 0.0, 15.6, 15.6, 0.15, 1.4, 0.3);
        Liner::lining([24.0, 24.0]).faced(
            &mut batch,
            [17.0, 17.0],
            Material::Darkened(self.exposure),
        );
        batch.forge(&paint, Material::RoughEnamel { albedo: rgb, seed });
        batch.paint(ui.painter());

        paint_engraved_text(
            ui.painter(),
            pos2(rect.center().x, rect.bottom() - 10.0),
            label,
            TypeRole::Annotation.monospace(ui.style()),
            chrome::MUTED,
            ink::KEYLINE,
        );
    }
}
