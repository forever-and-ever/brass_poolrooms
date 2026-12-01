#![expect(
    unused_crate_dependencies,
    reason = "the swatch atelier consumes egui, wgpu, and brass_foundry through the crate's version-locked workspace"
)]

mod support;
mod swatch_atelier {
    pub mod alloys;
    pub mod font_raster;
    pub mod forge;
    pub mod instruments;
    pub mod plates;
    pub mod positioners;
    pub mod selectors;
    pub mod switchgear;
    pub mod water_cursors;
}

use anyhow::Result;
use brass_poolrooms::{
    atelier::FoundryOpticsAtelier,
    chrome::{self, ScrewScroll, TypeRole},
    egui::{self, Key, vec2},
    water::{Surface, Wetness},
};
use support::Exhibit;
use swatch_atelier::{
    alloys::AlloysTab,
    font_raster::FontRasterTab,
    forge::{brass_rule, sweep_anvil},
    instruments::InstrumentsTab,
    plates::{PlatesTab, gang_switch_bar},
    positioners::Positioners,
    selectors::SelectorsTab,
    switchgear::{SwitchgearTab, compact_bat_toggle},
    water_cursors::WaterCursorsTab,
};

/// The benches, in tab order: what the hand works first, then what it is
/// made of and judged by, then the water it stands in.
const BENCHES: [&str; 8] = [
    "1 · SELECTORS",
    "2 · PLATES & KEYS",
    "3 · SWITCHGEAR",
    "4 · INSTRUMENTS",
    "5 · MATERIALS",
    "6 · OPTICS",
    "7 · TYPE",
    "8 · WATER & CURSORS",
];
/// Benches with a law of their own beyond what they show.
const OPTICS: usize = 5;
const TYPE: usize = 6;
const WATER: usize = 7;

struct SwatchAtelier {
    active_tab: usize,
    tab_wet: [bool; BENCHES.len()],
    cpu_renderer: Option<String>,
    selectors: SelectorsTab,
    plates: PlatesTab,
    switchgear: SwitchgearTab,
    instruments: InstrumentsTab,
    positioners: Positioners,
    alloys: AlloysTab,
    foundry_optics: FoundryOpticsAtelier,
    font_raster: FontRasterTab,
    water_cursors: WaterCursorsTab,
}

impl Default for SwatchAtelier {
    fn default() -> Self {
        let cpu_renderer = cpu_renderer();
        Self {
            active_tab: 0,
            // Interactive benches start submerged in live Poolrooms water;
            // Optics and Type open dry for unrefracted pixel judgment. The
            // living water is a hardware workload: on a CPU renderer every
            // bench opens dry.
            tab_wet: std::array::from_fn(|bench| {
                cpu_renderer.is_none() && bench != OPTICS && bench != TYPE
            }),
            cpu_renderer,
            selectors: SelectorsTab::default(),
            plates: PlatesTab::default(),
            switchgear: SwitchgearTab::default(),
            instruments: InstrumentsTab::default(),
            positioners: Positioners::default(),
            alloys: AlloysTab::default(),
            foundry_optics: FoundryOpticsAtelier::default(),
            font_raster: FontRasterTab::default(),
            water_cursors: WaterCursorsTab::default(),
        }
    }
}

impl Exhibit for SwatchAtelier {
    const TITLE: &'static str = "Poolrooms · Swatch Atelier";
    const SIZE: [f64; 2] = [1_340.0, 960.0];

    fn install(&self, ctx: &egui::Context) {
        self.font_raster.install(ctx);
        FontRasterTab::restore_production_transfer(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        sweep_anvil();
        // The number keys switch benches when no text input holds keyboard focus.
        let text_focused = ui.ctx().egui_wants_keyboard_input();
        let prev_tab = self.active_tab;
        if !text_focused {
            let keys = [
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
            ];
            ui.input(|i| {
                if !i.modifiers.any() {
                    for (idx, key) in keys.into_iter().enumerate() {
                        if i.key_pressed(key) {
                            self.active_tab = idx;
                        }
                    }
                }
            });
        }

        let wet = self.tab_wet[self.active_tab];
        water.set_wetness(if wet { Wetness::Wet } else { Wetness::Dry });

        if self.active_tab == TYPE {
            self.font_raster.apply_transfer(ui.ctx());
        } else {
            FontRasterTab::restore_production_transfer(ui.ctx());
        }
        if prev_tab == WATER && self.active_tab != WATER {
            WaterCursorsTab::deactivate(water);
        }

        let _panel = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(chrome::PAGE).inner_margin(20))
            .show(ui, |ui| {
                // Persistent Atelier Header + Forged Bat-Handle WET/DRY Switch + Gang-Switch Tab Bar
                let _ = ui.horizontal(|ui| {
                    let _ = ui.vertical(|ui| {
                        let _ = ui.label(chrome::title("POOLROOMS SWATCH ATELIER"));
                        let _ = ui.label(chrome::muted(
                            "unified WGPU experimental forge · 3D brass_foundry geometry · live shallow-water physics · keys 1–8 switch benches",
                        ));
                        if let Some(renderer) = &self.cpu_renderer {
                            let _ = ui.label(
                                TypeRole::Annotation
                                    .text(format!(
                                        "CPU RENDERER · {} · EVERY BENCH OPENS DRY · LIVING WATER WANTS A HARDWARE WEBGPU ADAPTER",
                                        renderer.to_uppercase(),
                                    ))
                                    .color(chrome::HOT),
                            );
                        }
                    });
                    let _ = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let _ = compact_bat_toggle(
                            ui,
                            water,
                            "atelier-master-wet",
                            &mut self.tab_wet[self.active_tab],
                            "WET",
                            "DRY",
                            true,
                        );
                        ui.add_space(10.0);
                        let _ = ui.label(TypeRole::Annotation.text(if self.tab_wet[self.active_tab] {
                            "LIVE BASIN"
                        } else {
                            "DRY BENCH"
                        }).color(if self.tab_wet[self.active_tab] {
                            chrome::HOT
                        } else {
                            chrome::MUTED
                        }));
                    });
                });

                ui.add_space(8.0);
                let tab_before = self.active_tab;
                let _ = gang_switch_bar(
                    ui,
                    water,
                    "atelier-tab-gang",
                    &BENCHES,
                    &mut self.active_tab,
                    true,
                );
                if tab_before == WATER && self.active_tab != WATER {
                    WaterCursorsTab::deactivate(water);
                }
                if self.active_tab != tab_before {
                    water.set_wetness(if self.tab_wet[self.active_tab] {
                        Wetness::Wet
                    } else {
                        Wetness::Dry
                    });
                }

                ui.add_space(6.0);
                brass_rule(ui);
                ui.add_space(6.0);

                let _scroll = ScrewScroll::vertical()
                    .id_salt(("swatch-atelier-scroll", self.active_tab))
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        ui.set_max_width(1_280.0);
                        match self.active_tab {
                            0 => self.selectors.show(ui, water),
                            1 => self.plates.show(ui, water),
                            2 => self.switchgear.show(ui, water),
                            3 => {
                                self.instruments.show(ui, water);
                                ui.add_space(12.0);
                                self.positioners.show(ui, water);
                            }
                            4 => self.alloys.show(ui, water),
                            OPTICS => self.foundry_optics.show(ui),
                            TYPE => {
                                let wet_slot = &mut self.tab_wet[TYPE];
                                self.font_raster.show(ui, water, wet_slot);
                            }
                            _ => self.water_cursors.show(ui, water),
                        }
                        ui.add_space(28.0);
                    });
            });

        // Subtle spacing guard so unused imports never happen even if refactored
        let _ = vec2(0.0, 0.0);
    }
}

/// The CPU renderer this page booted on, as its boot script judged the
/// adapter. A native run is never judged: there a CPU renderer is the
/// hermetic proof rig.
fn cpu_renderer() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let verdict = web_sys::window()?
            .document()?
            .document_element()?
            .get_attribute("data-webgpu-software")?;
        (verdict != "hardware").then_some(verdict)
    }
    #[cfg(not(target_arch = "wasm32"))]
    None
}

fn main() -> Result<()> {
    support::run(SwatchAtelier::default())
}
