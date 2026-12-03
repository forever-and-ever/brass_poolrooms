#![expect(
    unused_crate_dependencies,
    reason = "the gallery deliberately consumes egui and wgpu through the crate's version-locked re-exports"
)]

pub mod exhibits;
mod support;

use anyhow::Result;
use brass_poolrooms::{
    chrome, egui,
    water::{Surface, Wetness},
};
use exhibits::Cursors;
use support::Gallery;

#[derive(Default)]
struct LonginusForge;

impl Gallery for LonginusForge {
    const TITLE: &'static str = "Poolrooms · native cursor forge";
    const SIZE: [f64; 2] = [900.0, 520.0];

    fn ui(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        water.set_wetness(Wetness::Dry);
        let _panel = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(chrome::PAGE).inner_margin(32))
            .show(ui, |ui| {
                Cursors.show(ui);
            });
    }
}

fn main() -> Result<()> {
    support::run(LonginusForge)
}
