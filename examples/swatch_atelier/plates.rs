//! Cast Keycaps, Hinged Sections,
//! Universal 3D Lockout Grilles, Typewriter Aperture, and Architectural Trim.

use brass_foundry::{Model, Vec3};
use brass_poolrooms::{
    chrome::{
        self, Checkbox, CornerClose, LabelSide, MechanismSize, Monoglyph, Rail, Symbol, TypeRole,
    },
    egui::{self, Key, Rect, Response, Sense, Stroke, pos2, vec2},
    water::{Poke, Surface},
};

use super::apparatus::plate;
use super::forge::{
    ForgeBatch, Liner, RefusalShudder, Spring1D, beveled_slab, brass_rule, cylinder_segment,
    cylinder_z, frame_dt, paint_corner_brackets, paint_engraved_text, paint_inspection_tag,
    refusal_ping,
};
use super::lockout::{Edge, Grille};
use super::materials::{Material, finish, ink};

/// Heights above the panel: the face a Lockout Grille's shadow falls on, and
/// the tallest hardware a hatch header carries.
const RIM: f32 = 2.1;
const HATCH: f32 = 3.6;

/// Cast 3D low-profile stepped Keycap legend (visibly flatter than live plungers).
fn forged_keycap(ui: &mut egui::Ui, label: &str, depressed: f32) -> Response {
    let font = TypeRole::Label.monospace(ui.style());
    let g = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), chrome::TEXT);
    let w = (g.size().x + 18.0).max(26.0);
    let h = 22.0;
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::hover());

    let mut batch = ForgeBatch::new(rect.center());
    let hw = w * 0.5;
    let hh = h * 0.5;
    let skirt = beveled_slab(0.0, 0.0, hw, hh, 0.0, 1.4 - depressed * 0.5, 1.1);
    let cap_top = 1.9 - depressed * 0.85;
    let cap = beveled_slab(
        0.0,
        -0.3 + depressed * 0.4,
        hw - 2.0,
        hh - 2.0,
        1.1,
        cap_top,
        0.9,
    );
    batch.shadow(&skirt, -0.4, 150);
    batch.forge(&skirt, Material::Bronze(0.92));
    batch.forge(&cap, Material::Darkened(0.66 - depressed * 0.16));
    batch.paint(ui.painter());

    paint_engraved_text(
        ui.painter(),
        rect.center() + vec2(0.0, -0.3 + depressed * 0.6),
        label,
        font,
        if depressed > 0.2 {
            chrome::HOT
        } else {
            chrome::TEXT
        },
        ink::KEYLINE,
    );
    response
}

pub struct Plates {
    rail_val: f32,
    mono_latched: bool,
    typewriter_text: String,
    typewriter_shudder: RefusalShudder,
    carriage_x: Spring1D,
    captured_key: String,
    capture_press: f32,
    split_ratio: f32,
    corner_close_count: u32,
    legacy_check: bool,
    show_tag: bool,
}

impl Default for Plates {
    fn default() -> Self {
        Self {
            rail_val: 0.58,
            mono_latched: true,
            typewriter_text: "Poolrooms Typewriter · 60° bronze light".to_owned(),
            typewriter_shudder: RefusalShudder::default(),
            carriage_x: Spring1D::resting(0.5),
            captured_key: "Ctrl+K".to_owned(),
            capture_press: 0.0,
            split_ratio: 0.46,
            corner_close_count: 0,
            legacy_check: true,
            show_tag: true,
        }
    }
}

impl Plates {
    pub fn keycaps(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _ = ui.horizontal_wrapped(|ui| {
            let _ = forged_keycap(ui, "Ctrl+S", 0.0);
            let _ = forged_keycap(ui, "Alt+F", 0.0);
            let _ = forged_keycap(ui, "Shift+Tab", 0.0);
            let _ = forged_keycap(ui, "Esc", 0.0);
        });
        ui.add_space(8.0);
        let dt = frame_dt(ui.ctx());
        ui.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = ev
                {
                    let mut s = String::new();
                    if modifiers.ctrl {
                        s.push_str("Ctrl+");
                    }
                    if modifiers.alt {
                        s.push_str("Alt+");
                    }
                    if modifiers.shift {
                        s.push_str("Shift+");
                    }
                    s.push_str(key.name());
                    self.captured_key = s;
                    self.capture_press = 1.0;
                }
            }
        });
        if self.capture_press > 0.0 {
            self.capture_press = (self.capture_press - dt * 5.5).max(0.0);
            ui.ctx().request_repaint();
        }
        let _ = ui.horizontal(|ui| {
            let _ = ui.label(chrome::muted("LIVE KEY WELL (PRESS ANY KEY):"));
            let cap_resp = forged_keycap(ui, &self.captured_key, self.capture_press);
            if self.capture_press > 0.92 {
                water.click(cap_resp.rect);
            }
        });
    }

    /// The checkbox's own grille beside the same law carried to a monoglyph
    /// and a rail, both barred when `locked`.
    pub fn lockout(&mut self, ui: &mut egui::Ui, water: &mut Surface, locked: bool) {
        let _ = ui.horizontal(|ui| {
            let base_cb = ui
                .add_enabled_ui(false, |ui| {
                    Checkbox::without_text(&mut self.legacy_check)
                        .size(MechanismSize::Large)
                        .show(ui)
                })
                .inner;
            water.checkbox(&base_cb);
            ui.add_space(12.0);

            let m_resp = ui
                .add_enabled_ui(!locked, |ui| {
                    Monoglyph::symbol(Symbol::Lock)
                        .size(MechanismSize::Large)
                        .show_latched(ui, &mut self.mono_latched)
                })
                .inner;
            water.monoglyph(&m_resp);
            if locked {
                let r = m_resp.rect;
                let mut gb = ForgeBatch::new(r.center());
                // The wires come down on the rim of the Monoglyph's own
                // casing.
                let half = [r.width() * 0.5, r.height() * 0.5];
                let grille = Grille::over(Edge::upon(half), |x, y| {
                    if x.abs() <= half[0] && y.abs() <= half[1] {
                        HATCH
                    } else {
                        0.0
                    }
                })
                .riveted(RIM);
                grille.shade(&mut gb, RIM);
                grille.fit(&mut gb);
                gb.paint(ui.painter());
                let tap = ui.interact(r, ui.make_persistent_id("cage-tap"), Sense::click());
                if tap.clicked() {
                    refusal_ping(water, r);
                }
            }
            ui.add_space(14.0);

            let rail_resp = ui
                .add_enabled_ui(!locked, |ui| {
                    Rail::new(&mut self.rail_val, 0.0..=1.0)
                        .width(190.0)
                        .show(ui)
                })
                .inner;
            water.rail(&rail_resp);
            if locked {
                let r = rail_resp.rect;
                let mut pb = ForgeBatch::new(r.center());
                let pin_bar = cylinder_segment(
                    Vec3::new(-r.width() * 0.44, 0.0, 5.2),
                    Vec3::new(r.width() * 0.44, 0.0, 5.2),
                    1.6,
                    1.6,
                    8,
                );
                let collar_l = cylinder_z(-r.width() * 0.42, 0.0, 1.5, 6.2, 4.2, 3.6, 10);
                let collar_r = cylinder_z(r.width() * 0.42, 0.0, 1.5, 6.2, 4.2, 3.6, 10);
                pb.shadow(&pin_bar, 1.5, 195);
                pb.forge(&collar_l, Material::BluedSteel(1.1));
                pb.forge(&collar_r, Material::BluedSteel(1.1));
                pb.forge(&pin_bar, Material::Bronze(1.08));
                pb.paint(ui.painter());
                let tap = ui.interact(r, ui.make_persistent_id("pin-tap"), Sense::click());
                if tap.clicked() {
                    refusal_ping(water, r);
                }
            }
        });
    }

    pub fn typewriter(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let dt = frame_dt(ui.ctx());
        let (shud_dx, shud_active) = self.typewriter_shudder.offset(dt);
        let aperture_w = ui.available_width().min(620.0);
        let (outer_rect, _) = ui.allocate_exact_size(vec2(aperture_w, 40.0), Sense::hover());
        let draw_rect = outer_rect.translate(vec2(shud_dx, 0.0));

        let hw = draw_rect.width() * 0.5;
        let hh = draw_rect.height() * 0.5;
        let mut ab = ForgeBatch::new(draw_rect.center());
        Liner::lining([hw, hh]).faced(&mut ab, [hw - 5.0, hh - 5.0], finish::CAST);

        let fill_frac = ((self.typewriter_text.chars().count() as f32) / 48.0).clamp(0.0, 1.0);
        self.carriage_x.target = fill_frac;
        let car_moving = self.carriage_x.step(dt, 38.0, 0.78);
        let pip_x = -(hw - 16.0) + (2.0 * (hw - 16.0)) * self.carriage_x.pos.clamp(0.0, 1.0);
        let carriage = beveled_slab(pip_x, -(hh - 2.6), 6.5, 2.4, 2.6, 4.4, 0.8);
        ab.shadow(&carriage, 2.6, 175);
        ab.forge(&carriage, Material::Bronze(1.18));
        ab.paint(ui.painter());

        if car_moving || shud_active {
            ui.ctx().request_repaint();
        }

        let inner_rect = draw_rect.shrink2(vec2(10.0, 7.0));
        let before = self.typewriter_text.clone();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner_rect));
        let edit = child.add_sized(
            inner_rect.size(),
            egui::TextEdit::singleline(&mut self.typewriter_text)
                .frame(egui::Frame::NONE)
                .font(TypeRole::Body.monospace(child.style())),
        );
        if let Some(wake) = chrome::text_wake(ui, &edit, &before, &self.typewriter_text) {
            water.text(wake);
        }
        if edit.has_focus()
            && self.typewriter_text.is_empty()
            && ui.input(|i| i.key_pressed(Key::Backspace))
        {
            self.typewriter_shudder.trigger();
            refusal_ping(water, draw_rect);
        }

        ui.add_space(6.0);
        let _ = ui.horizontal(|ui| {
            if plate(ui, water, "SIMULATE MARGIN STOP REFUSAL") {
                self.typewriter_shudder.trigger();
                refusal_ping(water, draw_rect);
            }
        });
    }

    pub fn bulkhead(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let c = Checkbox::new(&mut self.show_tag, "Show Forged Inspection Tag")
            .label_side(LabelSide::Right)
            .size(MechanismSize::Small)
            .show(ui);
        water.checkbox(&c);
        ui.add_space(10.0);
        brass_rule(ui);
        ui.add_space(10.0);

        let stage_w = ui.available_width();
        let stage_h = 116.0;
        let (stage_rect, _) = ui.allocate_exact_size(vec2(stage_w, stage_h), Sense::hover());
        let split_x = stage_rect.left() + stage_w * self.split_ratio;
        let seam_rect =
            Rect::from_center_size(pos2(split_x, stage_rect.center().y), vec2(14.0, stage_h));
        let seam_resp = ui.interact(
            seam_rect,
            ui.make_persistent_id("bulkhead-seam"),
            Sense::drag(),
        );
        if seam_resp.dragged() {
            let delta = seam_resp.drag_delta().x;
            self.split_ratio = ((split_x + delta - stage_rect.left()) / stage_w).clamp(0.24, 0.76);
            if delta.abs() > 0.2 {
                water.poke(seam_rect, Poke::slide(1.6, delta * 3.0));
            }
        }

        let left_pane = Rect::from_min_max(stage_rect.min, pos2(split_x - 8.0, stage_rect.max.y));
        let right_pane = Rect::from_min_max(pos2(split_x + 8.0, stage_rect.min.y), stage_rect.max);

        let _ = ui.painter().rect_filled(left_pane, 2.0, chrome::PAGE);
        let _ = ui.painter().rect_stroke(
            left_pane,
            2.0,
            Stroke::new(1.0, chrome::EDGE),
            egui::StrokeKind::Inside,
        );
        let _ = ui.painter().rect_filled(right_pane, 2.0, chrome::PAGE);
        let _ = ui.painter().rect_stroke(
            right_pane,
            2.0,
            Stroke::new(1.0, chrome::EDGE),
            egui::StrokeKind::Inside,
        );

        paint_corner_brackets(ui.painter(), right_pane, 22.0, 4.5, true);
        let close =
            CornerClose::new()
                .size(MechanismSize::Small)
                .show(ui, right_pane, "bracket-close");
        water.corner_close(&close);
        if close.clicked() {
            self.corner_close_count = self.corner_close_count.saturating_add(1);
        }

        let mut sb = ForgeBatch::new(seam_rect.center());
        let spine = beveled_slab(0.0, 0.0, 4.2, stage_h * 0.48, 0.0, 2.6, 1.2);
        sb.shadow(&spine, -0.5, 175);
        sb.forge(
            &spine,
            Material::Bronze(if seam_resp.hovered() || seam_resp.dragged() {
                1.18
            } else {
                0.96
            }),
        );
        let mut knurl = Model::default();
        for k in -4..=4 {
            let y = (k as f32) * 5.2;
            knurl.append(beveled_slab(0.0, y, 2.8, 1.0, 2.5, 3.6, 0.4));
        }
        sb.forge(&knurl, Material::BluedSteel(1.1));
        sb.paint(ui.painter());

        paint_engraved_text(
            ui.painter(),
            left_pane.center(),
            "DRAG KNURLED BULKHEAD ->",
            TypeRole::Label.monospace(ui.style()),
            chrome::MUTED,
            ink::KEYLINE,
        );
        paint_engraved_text(
            ui.painter(),
            right_pane.center() + vec2(0.0, -24.0),
            format!(
                "CORNER-BRACKETED PANE · CLOSES: {}",
                self.corner_close_count
            ),
            TypeRole::Label.monospace(ui.style()),
            chrome::TEXT,
            ink::KEYLINE,
        );
        if self.show_tag {
            let _ = paint_inspection_tag(
                ui.painter(),
                right_pane.center() + vec2(0.0, 18.0),
                "INSPECTION TAG · TOOLTIP SWATCH",
                "chamfered bronze rim · riveted slate",
                ui.style(),
            );
        }
    }
}
