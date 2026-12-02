//! Tab 1: Plates, Interlocked Gang Switches, Cast Keycaps, Hinged Sections,
//! Universal 3D Lockout Grilles, Typewriter Aperture, and Architectural Trim.

use brass_foundry::{Model, Vec3};
use brass_poolrooms::{
    chrome::{
        self, Checkbox, CornerClose, LabelSide, MechanismSize, Monoglyph, Rail, Section, Symbol,
        TypeRole,
    },
    egui::{self, Color32, Key, Rect, Response, Sense, Stroke, pos2, vec2},
    water::{Poke, Surface},
};

use super::forge::{
    ForgeBatch, Liner, RefusalShudder, Spring1D, beveled_slab, brass_rule, cylinder_segment,
    cylinder_z, floor_quad, frame_dt, paint_corner_brackets, paint_engraved_text,
    paint_inspection_tag, recessed_casing, refusal_ping, sphere_dome, swatch_bay, tab_heading,
};
use super::lockout::{Edge, Grille, MOUNT};
use super::materials::{ENAMEL_CAUTION, ENAMEL_DANGER, ENAMEL_LOVE, ENAMEL_OPTIMAL, Material, ink};

/// Heights above the panel: the face a Lockout Grille's shadow falls on, and
/// the tallest hardware a hatch header carries.
const RIM: f32 = 2.1;
const HATCH: f32 = 3.6;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlateFinish {
    Bronze,
    Danger,
    Love,
    Caution,
    Optimal,
}

impl PlateFinish {
    fn face_material(self, pressed: f32) -> Material {
        match self {
            Self::Bronze => Material::Bronze(1.04 - 0.28 * pressed),
            Self::Danger | Self::Love | Self::Caution | Self::Optimal => {
                Material::Darkened(0.62 - 0.16 * pressed)
            }
        }
    }

    fn ink_and_soot(self, pressed: f32) -> (Color32, Color32) {
        if self == Self::Bronze {
            let ink = ink::STAMP;
            let lip = ink::STAMP_LIP;
            return (ink, lip);
        }
        let boost = 1.12 - 0.18 * pressed;
        let [r, g, b] = match self {
            Self::Bronze => [24.0, 18.0, 12.0],
            Self::Danger => ENAMEL_DANGER,
            Self::Love => ENAMEL_LOVE,
            Self::Caution => ENAMEL_CAUTION,
            Self::Optimal => ENAMEL_OPTIMAL,
        };
        (
            Color32::from_rgb(
                (r * boost).clamp(0.0, 255.0) as u8,
                (g * boost).clamp(0.0, 255.0) as u8,
                (b * boost).clamp(0.0, 255.0) as u8,
            ),
            ink::KEYLINE,
        )
    }
}

#[derive(Clone, Copy)]
struct PlateState {
    elevation: Spring1D,
    strike_timer: f32,
    shudder: RefusalShudder,
}

impl Default for PlateState {
    fn default() -> Self {
        Self {
            elevation: Spring1D::resting(1.0),
            strike_timer: 0.0,
            shudder: RefusalShudder::default(),
        }
    }
}

/// Paint and drive a forged 3D bronze Plate (momentary or latching, optional trailing keycap & lockout).
pub fn forged_plate(
    ui: &mut egui::Ui,
    water: &mut Surface,
    id: impl egui::AsIdSalt,
    label: &str,
    key_legend: Option<&str>,
    finish: PlateFinish,
    latched: Option<bool>,
    locked_out: bool,
    struck: bool,
    min_width: f32,
) -> (Response, bool) {
    let egui_id = ui.make_persistent_id(id);
    let mut state: PlateState = ui
        .ctx()
        .data_mut(|d| d.get_temp(egui_id))
        .unwrap_or_default();

    let font = TypeRole::Label.monospace(ui.style());
    let text_galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), chrome::TEXT);
    let legend_w = key_legend.map_or(0.0, |k| (k.len() as f32) * 7.5 + 16.0);
    let width = (text_galley.size().x + 36.0 + legend_w).max(min_width);
    let height = 30.0;
    let (rect, response) = ui.allocate_exact_size(
        vec2(width + 2.0 * MOUNT, height + 2.0 * MOUNT),
        Sense::click(),
    );

    let dt = frame_dt(ui.ctx());
    if struck && !locked_out {
        state.strike_timer = 0.14;
        state.elevation.vel -= 7.5;
        water.click(rect);
    }
    if state.strike_timer > 0.0 {
        state.strike_timer = (state.strike_timer - dt).max(0.0);
    }

    let clicked = !locked_out && response.clicked();
    if locked_out && response.clicked() {
        state.shudder.trigger();
        refusal_ping(water, rect);
    }
    if clicked {
        state.elevation.vel -= 6.0;
        water.poke(rect, Poke::basin(2.3));
    }

    let held = !locked_out && (response.is_pointer_button_down_on() || state.strike_timer > 0.0);
    let rest_z = if latched.unwrap_or(false) { 0.42 } else { 1.0 };
    state.elevation.target = if held { 0.06 } else { rest_z };
    let moving = state.elevation.step(dt, 36.0, 0.72);
    let (dx, shuddering) = state.shudder.offset(dt);
    if moving || shuddering || state.strike_timer > 0.0 {
        ui.ctx().request_repaint();
    }
    let _ = ui.ctx().data_mut(|d| d.insert_temp(egui_id, state));

    if !locked_out {
        chrome::tension(ui, &response);
    }

    let elev = state.elevation.pos.clamp(0.0, 1.15);
    let pressed = (1.0 - elev).clamp(0.0, 1.0);
    let hw = width * 0.5;
    let hh = height * 0.5;
    let center = rect.center() + vec2(dx, 0.0);

    let mut batch = ForgeBatch::new(center);
    let casing = Liner::lining([hw, hh]);
    casing.fit(&mut batch);

    let crown_top = 1.6 + elev * 2.8;
    let [wide, tall] = casing.berth();
    let crown = beveled_slab(0.0, 0.0, wide, tall, 0.1, crown_top, 1.35);
    batch.shadow(&crown, 0.1, 185);
    batch.forge(&crown, finish.face_material(pressed));

    if let Some(is_latched) = latched {
        let pip_mat = if is_latched {
            Material::RoughEnamel {
                albedo: ENAMEL_CAUTION,
                seed: 19,
            }
        } else {
            Material::Abyss
        };
        let pip = beveled_slab(
            -(hw - 9.0),
            0.0,
            1.6,
            5.5,
            crown_top - 0.1,
            crown_top + 0.35,
            0.3,
        );
        batch.forge(&pip, pip_mat);
    }

    if locked_out {
        let grille = Grille::over(Edge::about(casing.hole()), |x, y| {
            if x.abs() <= hw && y.abs() <= hh {
                crown_top
            } else {
                0.0
            }
        })
        .wrought(0.0);
        grille.shade(&mut batch, crown_top);
        grille.fit(&mut batch);
    }
    batch.paint(ui.painter());

    let text_center = pos2(
        center.x - legend_w * 0.45 + if latched.is_some() { 3.0 } else { 0.0 },
        center.y + pressed * 1.1,
    );
    let (ink, soot) = finish.ink_and_soot(pressed);
    paint_engraved_text(ui.painter(), text_center, label, font, ink, soot);

    if let Some(key) = key_legend {
        let well_center = pos2(
            center.x + hw - legend_w * 0.5 - 5.0,
            center.y + pressed * 1.1,
        );
        let mut kb = ForgeBatch::new(well_center);
        let kw = legend_w * 0.5 - 3.0;
        let kh = 8.0;
        let k_well = floor_quad(kw, kh, crown_top);
        let k_cap = beveled_slab(
            0.0,
            0.0,
            kw - 1.0,
            kh - 1.0,
            crown_top,
            crown_top + 0.9,
            0.5,
        );
        kb.forge(&k_well, Material::Abyss);
        kb.forge(&k_cap, Material::Darkened(0.92));
        kb.paint(ui.painter());
        paint_engraved_text(
            ui.painter(),
            well_center,
            key,
            TypeRole::Annotation.monospace(ui.style()),
            chrome::HOT,
            ink::KEYLINE,
        );
    }

    (response, clicked)
}

/// Reusable forged Interlocked Gang Switch (mechanical radio-key bank).
pub fn gang_switch_bar(
    ui: &mut egui::Ui,
    water: &mut Surface,
    id: impl egui::AsIdSalt,
    labels: &[&str],
    active: &mut usize,
    compact: bool,
) -> bool {
    let egui_id = ui.make_persistent_id(id);
    let count = labels.len();
    let mut springs: Vec<Spring1D> = ui.ctx().data_mut(|d| {
        d.get_temp::<Vec<Spring1D>>(egui_id).unwrap_or_else(|| {
            (0..count)
                .map(|i| Spring1D::resting(if i == *active { 0.28 } else { 1.0 }))
                .collect()
        })
    });
    if springs.len() != count {
        springs = (0..count)
            .map(|i| Spring1D::resting(if i == *active { 0.28 } else { 1.0 }))
            .collect();
    }

    let font = if compact {
        TypeRole::Annotation.monospace(ui.style())
    } else {
        TypeRole::Label.monospace(ui.style())
    };
    let key_h = if compact { 26.0 } else { 32.0 };
    let pad_x = if compact { 9.0 } else { 14.0 };
    let key_widths: Vec<f32> = labels
        .iter()
        .map(|lbl| {
            let g = ui
                .painter()
                .layout_no_wrap((*lbl).to_owned(), font.clone(), chrome::TEXT);
            (g.size().x + pad_x * 2.0).max(if compact { 60.0 } else { 86.0 })
        })
        .collect();
    let gap = 2.0;
    let margin = 4.0;
    let total_w: f32 =
        key_widths.iter().sum::<f32>() + gap * (count.saturating_sub(1) as f32) + margin * 2.0;
    let total_h = key_h + margin * 2.0;

    let (bank_rect, _) = ui.allocate_exact_size(vec2(total_w, total_h), Sense::hover());

    let mut bank_batch = ForgeBatch::new(bank_rect.center());
    let bhw = total_w * 0.5;
    let bhh = total_h * 0.5;
    let casing = recessed_casing(bhw, bhh, bhw - 3.0, bhh - 3.0, 0.0, 2.4, 0.9);
    let trough = floor_quad(bhw - 3.0, bhh - 3.0, 0.05);
    bank_batch.shadow(&casing, -0.5, 165);
    bank_batch.forge(&casing, Material::Darkened(1.02));
    bank_batch.forge(&trough, Material::Abyss);
    bank_batch.paint(ui.painter());

    let mut changed = false;
    let prev_active = *active;
    let mut prev_rect = None;
    let mut next_rect = None;
    let mut x = bank_rect.left() + margin;
    let mut key_rects = Vec::with_capacity(count);
    let mut hovered_idx = None;
    let mut pressed_idx = None;

    for (i, &kw) in key_widths.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, bank_rect.top() + margin), vec2(kw, key_h));
        let resp = ui.interact(r, egui_id.with(i), Sense::click());
        if resp.hovered() {
            hovered_idx = Some(i);
            chrome::shallow_tension(ui, &resp);
        }
        if resp.is_pointer_button_down_on() {
            pressed_idx = Some(i);
        }
        if resp.clicked() && i != *active {
            *active = i;
            changed = true;
            next_rect = Some(r);
        }
        if i == prev_active {
            prev_rect = Some(r);
        }
        key_rects.push(r);
        x += kw + gap;
    }

    if changed {
        if let Some(s) = springs.get_mut(*active) {
            s.vel -= 9.5;
        }
        if let Some(s) = springs.get_mut(prev_active) {
            s.vel += 11.0;
        }
        if let Some(nr) = next_rect {
            water.poke(nr, Poke::basin(2.4));
        }
        if let Some(pr) = prev_rect {
            water.poke(pr, Poke::ring(1.7));
        }
    }

    let dt = frame_dt(ui.ctx());
    let mut any_moving = false;
    for (i, s) in springs.iter_mut().enumerate() {
        s.target = if pressed_idx == Some(i) {
            0.05
        } else if i == *active {
            0.28
        } else {
            1.0
        };
        if s.step(dt, 34.0, 0.56) {
            any_moving = true;
        }
    }
    if any_moving {
        ui.ctx().request_repaint();
    }
    let _ = ui
        .ctx()
        .data_mut(|d| d.insert_temp(egui_id, springs.clone()));

    for (i, r) in key_rects.iter().enumerate() {
        let elev = springs[i].pos.clamp(0.0, 1.22);
        let pressed = (1.0 - elev).clamp(0.0, 1.0);
        let is_active = i == *active;
        let is_hovered = hovered_idx == Some(i);

        let mut kb = ForgeBatch::new(r.center());
        let khw = r.width() * 0.5 - 0.8;
        let khh = r.height() * 0.5 - 0.8;
        let top_z = 1.4 + elev * 3.0;
        let plunger = beveled_slab(0.0, 0.0, khw, khh, 0.1, top_z, 1.25);
        kb.shadow(&plunger, 0.1, 180);
        let mat = if is_active {
            Material::Darkened(0.62 + 0.10 * elev)
        } else if is_hovered {
            Material::Bronze(1.14)
        } else {
            Material::Bronze(0.98)
        };
        kb.forge(&plunger, mat);

        if is_active {
            let strip = beveled_slab(0.0, -(khh - 2.4), khw - 5.0, 1.35, top_z, top_z + 0.4, 0.25);
            kb.forge(
                &strip,
                Material::RoughEnamel {
                    albedo: ENAMEL_CAUTION,
                    seed: (i as u32) + 5,
                },
            );
        }
        kb.paint(ui.painter());

        let (ink, soot) = if is_active {
            (chrome::HOT, ink::KEYLINE)
        } else {
            (ink::STAMP, ink::STAMP_LIP)
        };
        paint_engraved_text(
            ui.painter(),
            r.center() + vec2(0.0, pressed * 1.2),
            labels[i],
            font.clone(),
            ink,
            soot,
        );
    }

    changed
}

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

/// Forged 3D Hinged Hatch Section with rotating bronze barrel hinge + 3D forged Lockout Grille.
fn forged_section(
    ui: &mut egui::Ui,
    water: &mut Surface,
    id: impl egui::AsIdSalt,
    title: &str,
    open: &mut bool,
    locked_out: bool,
    body: impl FnOnce(&mut egui::Ui),
) {
    let egui_id = ui.make_persistent_id(id);
    let mut hinge: Spring1D = ui
        .ctx()
        .data_mut(|d| d.get_temp(egui_id))
        .unwrap_or_else(|| Spring1D::resting(if *open && !locked_out { 1.0 } else { 0.0 }));
    let mut shudder: RefusalShudder = ui
        .ctx()
        .data_mut(|d| d.get_temp(egui_id.with("shudder")))
        .unwrap_or_default();

    if locked_out && *open {
        *open = false;
    }

    let width = ui.available_width().max(180.0);
    let header_h = 30.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, header_h + 2.0 * MOUNT), Sense::click());
    if response.clicked() {
        if locked_out {
            shudder.trigger();
            refusal_ping(water, rect);
        } else {
            *open = !*open;
            water.poke(rect, Poke::slide(1.8, if *open { 16.0 } else { -16.0 }));
        }
    }

    let dt = frame_dt(ui.ctx());
    hinge.target = if *open && !locked_out { 1.0 } else { 0.0 };
    let moving = hinge.step(dt, 28.0, 0.72);
    let (dx, shud) = shudder.offset(dt);
    if moving || shud {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| {
        let _ = d.insert_temp(egui_id, hinge);
        let _ = d.insert_temp(egui_id.with("shudder"), shudder);
    });
    if !locked_out {
        chrome::shallow_tension(ui, &response);
    }

    let angle = hinge.pos.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
    let hw = width * 0.5 - MOUNT;
    let hh = header_h * 0.5;
    let center = rect.center() + vec2(dx, 0.0);

    let mut batch = ForgeBatch::new(center);
    let bar = beveled_slab(0.0, 0.0, hw, hh, 0.0, 2.2, 1.0);
    batch.shadow(&bar, -0.5, 160);
    batch.forge(
        &bar,
        Material::Darkened(if response.hovered() && !locked_out {
            1.15
        } else {
            1.0
        }),
    );

    let hx = -hw + 16.0;
    let pin = cylinder_z(hx, 0.0, 1.8, 4.4, 4.4, 3.8, 12);
    let cap_rivet = sphere_dome(hx, 0.0, 4.4, 2.0, 2.0, 1.2, 4, 8, true);
    let tip = Vec3::new(hx + angle.cos() * 8.5, angle.sin() * 8.5, 3.4);
    let flap = cylinder_segment(Vec3::new(hx, 0.0, 3.4), tip, 2.0, 1.1, 8);
    batch.shadow(&pin, 2.2, 175);
    batch.shadow(&flap, 2.2, 175);
    batch.forge(&pin, Material::BluedSteel(1.1));
    batch.forge(&flap, Material::Bronze(1.15));
    batch.forge(&cap_rivet, Material::Bronze(1.2));

    if locked_out {
        let grille = Grille::over(Edge::about([hw, hh]), |x, y| {
            if x.abs() <= hw && y.abs() <= hh {
                HATCH
            } else {
                0.0
            }
        })
        .wrought(0.0);
        grille.shade(&mut batch, RIM);
        grille.fit(&mut batch);
    }
    batch.paint(ui.painter());

    paint_engraved_text(
        ui.painter(),
        pos2(center.x - hw + 34.0 + (title.len() as f32) * 3.8, center.y),
        title,
        TypeRole::Label.monospace(ui.style()),
        if *open { chrome::HOT } else { chrome::TEXT },
        ink::KEYLINE,
    );

    if *open && !locked_out {
        let _ = egui::Frame::new()
            .fill(chrome::PAGE)
            .stroke(Stroke::new(1.0, chrome::EDGE))
            .inner_margin(egui::Margin::same(10))
            .show(ui, body);
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "swatch bench holds independent interactive state for six unrelated control demos"
)]
pub struct PlatesTab {
    latched_modes: [bool; 3],
    strike_pulse: bool,
    gang_mode: usize,
    gang_filter: usize,
    section_open: bool,
    section_locked: bool,
    legacy_section_locked: bool,
    rail_val: f32,
    rail_locked: bool,
    mono_latched: bool,
    mono_locked: bool,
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

impl Default for PlatesTab {
    fn default() -> Self {
        Self {
            latched_modes: [true, false, false],
            strike_pulse: false,
            gang_mode: 1,
            gang_filter: 0,
            section_open: true,
            section_locked: false,
            legacy_section_locked: true,
            rail_val: 0.58,
            rail_locked: true,
            mono_latched: true,
            mono_locked: true,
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

impl PlatesTab {
    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        tab_heading(
            ui,
            "PLATES, GANG SWITCHES, KEYCAPS & ARCHITECTURAL HARDWARE",
            "retiring flat egui buttons, sections, keycaps, text fields, and dividers with coherent 3D bronze geometry",
        );

        swatch_bay(
            ui,
            "01 · FORGED BRONZE PLATES (RETIRING 128 FLAT EGUI BUTTONS)",
            "real z-travel · cast socket shadow · latching elevation · inline key-wells · strike & lockout refusal",
            |ui| {
                let mut strike_now = self.strike_pulse;
                self.strike_pulse = false;
                if ui.input(|i| i.key_pressed(Key::F9)) {
                    strike_now = true;
                }

                let _ = ui.horizontal_wrapped(|ui| {
                    let _ = ui.label(chrome::muted("LEGACY FLAT:"));
                    let flat = ui.button("Deploy");
                    chrome::tension(ui, &flat);
                    if flat.clicked() {
                        water.click(flat.rect);
                    }
                    ui.add_space(12.0);
                    let _ = ui.label(chrome::muted("FORGED PLATES:"));

                    let (_, _) = forged_plate(
                        ui,
                        water,
                        "plate-momentary",
                        "FORGE",
                        Some("F9"),
                        PlateFinish::Bronze,
                        None,
                        false,
                        strike_now,
                        108.0,
                    );
                    let (_, danger_hit) = forged_plate(
                        ui,
                        water,
                        "plate-danger",
                        "PURGE",
                        Some("Del"),
                        PlateFinish::Danger,
                        None,
                        false,
                        false,
                        114.0,
                    );
                    if danger_hit {
                        water.thwack(ui.max_rect(), 1.4);
                    }
                    let (_, _) = forged_plate(
                        ui,
                        water,
                        "plate-love",
                        "FAVORITE",
                        Some("H"),
                        PlateFinish::Love,
                        None,
                        false,
                        false,
                        120.0,
                    );
                    let (_, _) = forged_plate(
                        ui,
                        water,
                        "plate-optimal",
                        "SETTLED",
                        None,
                        PlateFinish::Optimal,
                        None,
                        false,
                        false,
                        96.0,
                    );
                    let (_, _) = forged_plate(
                        ui,
                        water,
                        "plate-locked",
                        "LOCKED",
                        None,
                        PlateFinish::Bronze,
                        None,
                        true,
                        false,
                        98.0,
                    );
                });

                ui.add_space(8.0);
                let _ = ui.horizontal_wrapped(|ui| {
                    let _ = ui.label(chrome::muted("LATCHING PLATES:"));
                    for (idx, (name, fin)) in [
                        ("GRID SNAP", PlateFinish::Bronze),
                        ("CAUTION HOLD", PlateFinish::Caution),
                        ("SOLVER LOCK", PlateFinish::Optimal),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let (_, hit) = forged_plate(
                            ui,
                            water,
                            ("latch-plate", idx),
                            name,
                            None,
                            fin,
                            Some(self.latched_modes[idx]),
                            false,
                            false,
                            126.0,
                        );
                        if hit {
                            self.latched_modes[idx] = !self.latched_modes[idx];
                        }
                    }
                    ui.add_space(10.0);
                    let (_, fire_strike) = forged_plate(
                        ui,
                        water,
                        "trigger-strike",
                        "TEST STRIKE -> FORGE",
                        None,
                        PlateFinish::Bronze,
                        None,
                        false,
                        false,
                        164.0,
                    );
                    if fire_strike {
                        self.strike_pulse = true;
                    }
                });
            },
        );

        ui.add_space(12.0);

        ui.columns(2, |cols| {
            swatch_bay(
                &mut cols[0],
                "02 · INTERLOCKED GANG SWITCHES (MECHANICAL RADIO BANKS)",
                "pressing one bronze key kicks the previously seated key back up with opposing dipole ripples",
                |ui| {
                    let _ = gang_switch_bar(
                        ui,
                        water,
                        "gang-mode",
                        &["SURVEY", "FORGE", "INSPECT", "EXPORT"],
                        &mut self.gang_mode,
                        false,
                    );
                    ui.add_space(10.0);
                    let _ = gang_switch_bar(
                        ui,
                        water,
                        "gang-filter",
                        &["ALL", "ACTIVE", "FAVORED", "LOCKED", "STALE"],
                        &mut self.gang_filter,
                        true,
                    );
                },
            );

            swatch_bay(
                &mut cols[1],
                "03 · CAST STEPPED KEYCAPS VS FLAT LEGENDS",
                "low-profile concave bronze caps — distinct in elevation from pressable Monoglyphs",
                |ui| {
                    let _ = ui.horizontal_wrapped(|ui| {
                        let _ = ui.label(chrome::muted("LEGACY FLAT:"));
                        let _ = chrome::Keycap::new("Ctrl+S").show(ui);
                        let _ = chrome::Keycap::new("Alt+F").show(ui);
                        let _ = chrome::Keycap::new("Esc").show(ui);
                    });
                    ui.add_space(8.0);
                    let _ = ui.horizontal_wrapped(|ui| {
                        let _ = ui.label(chrome::muted("FORGED CAST:"));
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
                },
            );
        });

        ui.add_space(12.0);

        ui.columns(2, |cols| {
            swatch_bay(
                &mut cols[0],
                "04 · HINGED HATCH SECTION & 3D LOCKOUT GRILLE",
                "rotating bronze barrel hinge & real 3D wire grille vs legacy flat Section",
                |ui| {
                    let _ = ui.horizontal(|ui| {
                        let c1 = Checkbox::new(&mut self.section_locked, "Lock 3D Hatch")
                            .label_side(LabelSide::Right)
                            .size(MechanismSize::Small)
                            .show(ui);
                        water.checkbox(&c1);
                        ui.add_space(12.0);
                        let c2 = Checkbox::new(&mut self.legacy_section_locked, "Lock Legacy")
                            .label_side(LabelSide::Right)
                            .size(MechanismSize::Small)
                            .show(ui);
                        water.checkbox(&c2);
                    });
                    ui.add_space(8.0);
                    forged_section(
                        ui,
                        water,
                        "forged-hatch-demo",
                        "FORGED HINGED HATCH",
                        &mut self.section_open,
                        self.section_locked,
                        |ui| {
                            let _ = ui.label(chrome::muted(
                                "The barrel hinge pivots 90° and emits a directional FoldWake.",
                            ));
                        },
                    );
                    ui.add_space(6.0);
                    let mut locked_sample = false;
                    forged_section(
                        ui,
                        water,
                        "forged-hatch-locked-sample",
                        "FORGED HATCH · 3D GRILLE",
                        &mut locked_sample,
                        true,
                        |_| {},
                    );
                    ui.add_space(8.0);
                    let mut legacy = Section::new("LEGACY FLAT SECTION").default_open(false);
                    if self.legacy_section_locked {
                        legacy = legacy.locked_out(
                            "Compare legacy 2D line-stroke grille vs 3D forged grille above",
                        );
                    }
                    let sec_resp = legacy.show(ui, "legacy-sec-demo", |ui| {
                        let _ = ui.label(chrome::muted("Flat egui Frame + 2D stroke grille."));
                    });
                    water.fold(sec_resp.wake);
                },
            );

            swatch_bay(
                &mut cols[1],
                "05 · UNIVERSAL LOCKOUT PARITY (MONOGLYPH & RAIL)",
                "extending Checkbox's welded-wire cage & locking pin law across every mechanism",
                |ui| {
                    let _ = ui.horizontal(|ui| {
                        let c1 = Checkbox::new(&mut self.mono_locked, "Cage Monoglyph")
                            .label_side(LabelSide::Right)
                            .size(MechanismSize::Small)
                            .show(ui);
                        water.checkbox(&c1);
                        ui.add_space(10.0);
                        let c2 = Checkbox::new(&mut self.rail_locked, "Pin Rail")
                            .label_side(LabelSide::Right)
                            .size(MechanismSize::Small)
                            .show(ui);
                        water.checkbox(&c2);
                    });
                    ui.add_space(10.0);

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
                            .add_enabled_ui(!self.mono_locked, |ui| {
                                Monoglyph::symbol(Symbol::Lock)
                                    .size(MechanismSize::Large)
                                    .show_latched(ui, &mut self.mono_latched)
                            })
                            .inner;
                        water.monoglyph(&m_resp);
                        if self.mono_locked {
                            let r = m_resp.rect;
                            let mut gb = ForgeBatch::new(r.center());
                            // The Monoglyph allocates its lockout envelope, so
                            // the feet stand at the edge of its own rect.
                            let half = [r.width() * 0.5 - MOUNT, r.height() * 0.5 - MOUNT];
                            let grille = Grille::over(Edge::about(half), |x, y| {
                                if x.abs() <= half[0] && y.abs() <= half[1] {
                                    HATCH
                                } else {
                                    0.0
                                }
                            })
                            .wrought(0.0);
                            grille.shade(&mut gb, RIM);
                            grille.fit(&mut gb);
                            gb.paint(ui.painter());
                            let tap =
                                ui.interact(r, ui.make_persistent_id("cage-tap"), Sense::click());
                            if tap.clicked() {
                                refusal_ping(water, r);
                            }
                        }
                        ui.add_space(14.0);

                        let rail_resp = ui
                            .add_enabled_ui(!self.rail_locked, |ui| {
                                Rail::new(&mut self.rail_val, 0.0..=1.0)
                                    .width(190.0)
                                    .show(ui)
                            })
                            .inner;
                        water.rail(&rail_resp);
                        if self.rail_locked {
                            let r = rail_resp.rect;
                            let mut pb = ForgeBatch::new(r.center());
                            let pin_bar = cylinder_segment(
                                Vec3::new(-r.width() * 0.44, 0.0, 5.2),
                                Vec3::new(r.width() * 0.44, 0.0, 5.2),
                                1.6,
                                1.6,
                                8,
                            );
                            let collar_l =
                                cylinder_z(-r.width() * 0.42, 0.0, 1.5, 6.2, 4.2, 3.6, 10);
                            let collar_r =
                                cylinder_z(r.width() * 0.42, 0.0, 1.5, 6.2, 4.2, 3.6, 10);
                            pb.shadow(&pin_bar, 1.5, 195);
                            pb.forge(&collar_l, Material::BluedSteel(1.1));
                            pb.forge(&collar_r, Material::BluedSteel(1.1));
                            pb.forge(&pin_bar, Material::Bronze(1.08));
                            pb.paint(ui.painter());
                            let tap =
                                ui.interact(r, ui.make_persistent_id("pin-tap"), Sense::click());
                            if tap.clicked() {
                                refusal_ping(water, r);
                            }
                        }
                    });
                },
            );
        });

        ui.add_space(12.0);

        swatch_bay(
            ui,
            "06 · TYPEWRITER APERTURE (FORGED TEXTEDIT) & ARCHITECTURAL TRIM",
            "sunken bronze platen casing with live sliding carriage pip · milled brass rule · knurled bulkhead splitter · corner brackets",
            |ui| {
                let dt = frame_dt(ui.ctx());
                let (shud_dx, shud_active) = self.typewriter_shudder.offset(dt);
                let aperture_w = ui.available_width().min(620.0);
                let (outer_rect, _) =
                    ui.allocate_exact_size(vec2(aperture_w, 40.0), Sense::hover());
                let draw_rect = outer_rect.translate(vec2(shud_dx, 0.0));

                let hw = draw_rect.width() * 0.5;
                let hh = draw_rect.height() * 0.5;
                let mut ab = ForgeBatch::new(draw_rect.center());
                let casing = recessed_casing(hw, hh, hw - 5.0, hh - 5.0, 0.0, 2.8, 1.2);
                let slot = floor_quad(hw - 5.0, hh - 5.0, 0.08);
                ab.shadow(&casing, -0.5, 170);
                ab.forge(&casing, Material::Darkened(1.06));
                ab.forge(&slot, Material::Abyss);

                let fill_frac =
                    ((self.typewriter_text.chars().count() as f32) / 48.0).clamp(0.0, 1.0);
                self.carriage_x.target = fill_frac;
                let car_moving = self.carriage_x.step(dt, 38.0, 0.78);
                let pip_x =
                    -(hw - 16.0) + (2.0 * (hw - 16.0)) * self.carriage_x.pos.clamp(0.0, 1.0);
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
                    let (_, hit) = forged_plate(
                        ui,
                        water,
                        "margin-refusal",
                        "SIMULATE MARGIN STOP REFUSAL",
                        None,
                        PlateFinish::Caution,
                        None,
                        false,
                        false,
                        220.0,
                    );
                    if hit {
                        self.typewriter_shudder.trigger();
                        refusal_ping(water, draw_rect);
                    }
                    ui.add_space(10.0);
                    let c = Checkbox::new(&mut self.show_tag, "Show Forged Inspection Tag")
                        .label_side(LabelSide::Right)
                        .size(MechanismSize::Small)
                        .show(ui);
                    water.checkbox(&c);
                });

                ui.add_space(10.0);
                brass_rule(ui);
                ui.add_space(10.0);

                let stage_w = ui.available_width();
                let stage_h = 116.0;
                let (stage_rect, _) =
                    ui.allocate_exact_size(vec2(stage_w, stage_h), Sense::hover());
                let split_x = stage_rect.left() + stage_w * self.split_ratio;
                let seam_rect = Rect::from_center_size(
                    pos2(split_x, stage_rect.center().y),
                    vec2(14.0, stage_h),
                );
                let seam_resp = ui.interact(
                    seam_rect,
                    ui.make_persistent_id("bulkhead-seam"),
                    Sense::drag(),
                );
                if seam_resp.dragged() {
                    let delta = seam_resp.drag_delta().x;
                    self.split_ratio =
                        ((split_x + delta - stage_rect.left()) / stage_w).clamp(0.24, 0.76);
                    if delta.abs() > 0.2 {
                        water.poke(seam_rect, Poke::slide(1.6, delta * 3.0));
                    }
                }

                let left_pane =
                    Rect::from_min_max(stage_rect.min, pos2(split_x - 8.0, stage_rect.max.y));
                let right_pane =
                    Rect::from_min_max(pos2(split_x + 8.0, stage_rect.min.y), stage_rect.max);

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
                let close = CornerClose::new().size(MechanismSize::Small).show(
                    ui,
                    right_pane,
                    "bracket-close",
                );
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
            },
        );
    }
}
