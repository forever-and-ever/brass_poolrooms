//! Tab 8: Font Raster Atelier (preserved intact inside the unified Swatch Atelier).

use std::sync::Arc;

use brass_poolrooms::{
    chrome::{self, FontScale, NumberInput, TypeRole},
    egui::{self, FontData, FontDefinitions, FontFamily, FontId, FontTweak, RichText},
    water::Surface,
};
use egui::epaint::{
    FontColorTransferFunction,
    text::{HintingTarget, SmoothHinting},
};
const CMU_REGULAR: &[u8] = include_bytes!("../../assets/fonts/atelier/cmu-typewriter/cmuntt.ttf");
const CMU_EMPHASIS: &[u8] = include_bytes!("../../assets/fonts/atelier/cmu-typewriter/cmuntb.otf");
const CM_GRADE_0: &[u8] = include_bytes!(
    "../../assets/fonts/atelier/cm-graded/ComputerModernGradedG0Typewriter10Regular.otf"
);
const CM_GRADE_10: &[u8] = include_bytes!(
    "../../assets/fonts/atelier/cm-graded/ComputerModernGradedG10Typewriter10Regular.otf"
);
const CM_GRADE_19: &[u8] = include_bytes!(
    "../../assets/fonts/atelier/cm-graded/ComputerModernGradedG19Typewriter10Regular.otf"
);
const CM_GRADE_32: &[u8] = include_bytes!(
    "../../assets/fonts/atelier/cm-graded/ComputerModernGradedG32Typewriter10Regular.otf"
);
const CM_GRADE_44: &[u8] = include_bytes!(
    "../../assets/fonts/atelier/cm-graded/ComputerModernGradedG44Typewriter10Regular.otf"
);
const CM_GRADE_57: &[u8] = include_bytes!(
    "../../assets/fonts/atelier/cm-graded/ComputerModernGradedG57Typewriter10Regular.otf"
);
const CM_GRADE_72: &[u8] = include_bytes!(
    "../../assets/fonts/atelier/cm-graded/ComputerModernGradedG72Typewriter10Regular.otf"
);
const PRODUCTION_FACE_INDEX: usize = 1;
const PRODUCTION_PROFILE_INDEX: usize = 5;
const PRODUCTION_TRANSFER: Transfer = Transfer::Dark;

#[derive(Clone, Copy)]
struct Face {
    slug: &'static str,
    name: &'static str,
    province: &'static str,
    regular: &'static [u8],
    emphasis: &'static [u8],
}

const FACES: &[Face] = &[
    Face {
        slug: "cmu-typewriter",
        name: "CMU TYPEWRITER",
        province: "CM Unicode regular",
        regular: CMU_REGULAR,
        emphasis: CMU_EMPHASIS,
    },
    Face {
        slug: "poolrooms-typewriter-light",
        name: "POOLROOMS TYPEWRITER LIGHT",
        province: "production face · CMU light + owned glyph map",
        regular: include_bytes!("../../assets/fonts/poolrooms/PoolroomsTypewriter-Light.otf"),
        emphasis: CMU_EMPHASIS,
    },
    Face {
        slug: "cm-graded-0",
        name: "CM GRADED · G0",
        province: "exact CM metrics · grade 0",
        regular: CM_GRADE_0,
        emphasis: CM_GRADE_0,
    },
    Face {
        slug: "cm-graded-10",
        name: "CM GRADED · G10",
        province: "exact CM metrics · grade 10",
        regular: CM_GRADE_10,
        emphasis: CM_GRADE_10,
    },
    Face {
        slug: "cm-graded-19",
        name: "CM GRADED · G19",
        province: "package default · grade 19",
        regular: CM_GRADE_19,
        emphasis: CM_GRADE_19,
    },
    Face {
        slug: "cm-graded-32",
        name: "CM GRADED · G32",
        province: "exact CM metrics · grade 32",
        regular: CM_GRADE_32,
        emphasis: CM_GRADE_32,
    },
    Face {
        slug: "cm-graded-44",
        name: "CM GRADED · G44",
        province: "exact CM metrics · grade 44",
        regular: CM_GRADE_44,
        emphasis: CM_GRADE_44,
    },
    Face {
        slug: "cm-graded-57",
        name: "CM GRADED · G57",
        province: "exact CM metrics · grade 57",
        regular: CM_GRADE_57,
        emphasis: CM_GRADE_57,
    },
    Face {
        slug: "cm-graded-72",
        name: "CM GRADED · G72",
        province: "exact CM metrics · grade 72",
        regular: CM_GRADE_72,
        emphasis: CM_GRADE_72,
    },
    Face {
        slug: "latin-modern-mono-8",
        name: "LATIN MODERN MONO 8",
        province: "small optical master · direct CM",
        regular: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmono8-regular.otf"),
        emphasis: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmono8-regular.otf"),
    },
    Face {
        slug: "latin-modern-mono-9",
        name: "LATIN MODERN MONO 9",
        province: "small optical master · direct CM",
        regular: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmono9-regular.otf"),
        emphasis: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmono9-regular.otf"),
    },
    Face {
        slug: "latin-modern-mono-10",
        name: "LATIN MODERN MONO 10",
        province: "former production face · direct CM descendant",
        regular: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmono10-regular.otf"),
        emphasis: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmono10-regular.otf"),
    },
    Face {
        slug: "latin-modern-mono-12",
        name: "LATIN MODERN MONO 12",
        province: "larger CM optical master",
        regular: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmono12-regular.otf"),
        emphasis: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmono12-regular.otf"),
    },
    Face {
        slug: "latin-modern-mono-light-10",
        name: "LATIN MODERN MONO LIGHT",
        province: "CM light / bold pair",
        regular: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmonolt10-regular.otf"),
        emphasis: include_bytes!("../../assets/fonts/atelier/latin-modern/lmmonolt10-bold.otf"),
    },
    Face {
        slug: "latin-modern-mono-light-condensed-10",
        name: "LATIN MODERN MONO CONDENSED",
        province: "CM light condensed master",
        regular: include_bytes!(
            "../../assets/fonts/atelier/latin-modern/lmmonoltcond10-regular.otf"
        ),
        emphasis: include_bytes!(
            "../../assets/fonts/atelier/latin-modern/lmmonoltcond10-regular.otf"
        ),
    },
    Face {
        slug: "new-cm-mono-10",
        name: "NEW CM MONO 10",
        province: "expanded CM regular / book",
        regular: include_bytes!(
            "../../assets/fonts/atelier/new-computer-modern/NewCMMono10-Regular.otf"
        ),
        emphasis: include_bytes!(
            "../../assets/fonts/atelier/new-computer-modern/NewCMMono10-Book.otf"
        ),
    },
    Face {
        slug: "courier-prime",
        name: "COURIER PRIME",
        province: "screenplay Courier redrawing",
        regular: include_bytes!(
            "../../assets/fonts/atelier/courier-prime/CourierPrime-Regular.ttf"
        ),
        emphasis: include_bytes!("../../assets/fonts/atelier/courier-prime/CourierPrime-Bold.ttf"),
    },
    Face {
        slug: "courier-prime-code",
        name: "COURIER PRIME CODE",
        province: "code-tuned Courier Prime",
        regular: include_bytes!(
            "../../assets/fonts/atelier/courier-prime-code/CourierPrimeCode-Regular.ttf"
        ),
        emphasis: include_bytes!(
            "../../assets/fonts/atelier/courier-prime-code/CourierPrimeCode-Regular.ttf"
        ),
    },
    Face {
        slug: "tex-gyre-cursor",
        name: "TEX GYRE CURSOR",
        province: "extended Nimbus / Courier",
        regular: include_bytes!(
            "../../assets/fonts/atelier/tex-gyre-cursor/texgyrecursor-regular.otf"
        ),
        emphasis: include_bytes!(
            "../../assets/fonts/atelier/tex-gyre-cursor/texgyrecursor-bold.otf"
        ),
    },
    Face {
        slug: "nimbus-mono-ps",
        name: "NIMBUS MONO PS",
        province: "URW Courier master",
        regular: include_bytes!("../../assets/fonts/atelier/nimbus-mono/NimbusMonoPS-Regular.otf"),
        emphasis: include_bytes!("../../assets/fonts/atelier/nimbus-mono/NimbusMonoPS-Bold.otf"),
    },
    Face {
        slug: "liberation-mono",
        name: "LIBERATION MONO",
        province: "Courier New metric branch",
        regular: include_bytes!(
            "../../assets/fonts/atelier/liberation-mono/LiberationMono-Regular.ttf"
        ),
        emphasis: include_bytes!(
            "../../assets/fonts/atelier/liberation-mono/LiberationMono-Bold.ttf"
        ),
    },
    Face {
        slug: "cousine",
        name: "COUSINE",
        province: "ChromeOS Courier metric branch",
        regular: include_bytes!("../../assets/fonts/atelier/cousine/Cousine-Regular.ttf"),
        emphasis: include_bytes!("../../assets/fonts/atelier/cousine/Cousine-Bold.ttf"),
    },
];

#[derive(Clone, Copy)]
struct RasterProfile {
    slug: &'static str,
    name: &'static str,
    province: &'static str,
    hinting: bool,
    target: HintingTarget,
    subpixel_binning: bool,
}

const SMOOTH_STABLE: HintingTarget = HintingTarget::Smooth(SmoothHinting {
    light: false,
    symmetric_rendering: true,
    preserve_linear_metrics: true,
});
const SMOOTH_GRID_FIT: HintingTarget = HintingTarget::Smooth(SmoothHinting {
    light: false,
    symmetric_rendering: false,
    preserve_linear_metrics: false,
});
const SMOOTH_ASYMMETRIC: HintingTarget = HintingTarget::Smooth(SmoothHinting {
    light: false,
    symmetric_rendering: false,
    preserve_linear_metrics: true,
});
const SMOOTH_LIGHT: HintingTarget = HintingTarget::Smooth(SmoothHinting {
    light: true,
    symmetric_rendering: true,
    preserve_linear_metrics: true,
});

const PROFILES: &[RasterProfile] = &[
    RasterProfile {
        slug: "stable-phases",
        name: "STABLE PHASES",
        province: "stable hint · 4 phases",
        hinting: true,
        target: SMOOTH_STABLE,
        subpixel_binning: true,
    },
    RasterProfile {
        slug: "fixed-phase",
        name: "FIXED PHASE",
        province: "stable hint · no bins",
        hinting: true,
        target: SMOOTH_STABLE,
        subpixel_binning: false,
    },
    RasterProfile {
        slug: "grid-fit",
        name: "GRID FIT",
        province: "full x/y fit · no bins",
        hinting: true,
        target: SMOOTH_GRID_FIT,
        subpixel_binning: false,
    },
    RasterProfile {
        slug: "asymmetric",
        name: "ASYMMETRIC",
        province: "x shape fit · stable metrics",
        hinting: true,
        target: SMOOTH_ASYMMETRIC,
        subpixel_binning: false,
    },
    RasterProfile {
        slug: "light-hint",
        name: "LIGHT HINT",
        province: "vertical fit · no bins",
        hinting: true,
        target: SMOOTH_LIGHT,
        subpixel_binning: false,
    },
    RasterProfile {
        slug: "mono-hint",
        name: "MONO HINT",
        province: "hard grid target · no bins",
        hinting: true,
        target: HintingTarget::Mono,
        subpixel_binning: false,
    },
    RasterProfile {
        slug: "unhinted-phases",
        name: "UNHINTED 4×",
        province: "outline faithful · 4 phases",
        hinting: false,
        target: SMOOTH_STABLE,
        subpixel_binning: true,
    },
    RasterProfile {
        slug: "unhinted-fixed",
        name: "UNHINTED 1×",
        province: "outline faithful · no bins",
        hinting: false,
        target: SMOOTH_STABLE,
        subpixel_binning: false,
    },
];

impl RasterProfile {
    fn tweak(self) -> FontTweak {
        FontTweak {
            hinting: Some(self.hinting),
            hinting_target: self.target,
            subpixel_binning: Some(self.subpixel_binning),
            ..FontTweak::default()
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Weight {
    #[default]
    Regular,
    Emphasis,
}

impl Weight {
    const fn name(self) -> &'static str {
        match self {
            Self::Regular => "REGULAR / TEXT",
            Self::Emphasis => "EMPHASIS / MEDIUM",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Transfer {
    Dark,
    Gamma65,
    Gamma80,
    #[default]
    Raw,
}

impl Transfer {
    const ALL: [Self; 4] = [Self::Dark, Self::Gamma65, Self::Gamma80, Self::Raw];

    const fn name(self) -> &'static str {
        match self {
            Self::Dark => "DARK SHARP",
            Self::Gamma65 => "GAMMA 0.65",
            Self::Gamma80 => "GAMMA 0.80",
            Self::Raw => "RAW COVERAGE",
        }
    }

    const fn law(self) -> FontColorTransferFunction {
        match self {
            Self::Dark => FontColorTransferFunction::TwoCoverageMinusCoverageSq,
            Self::Gamma65 => FontColorTransferFunction::Gamma(0.65),
            Self::Gamma80 => FontColorTransferFunction::Gamma(0.80),
            Self::Raw => FontColorTransferFunction::Off,
        }
    }
}

#[derive(Clone, Copy)]
struct SpecimenScale {
    points: [f32; TypeRole::ALL.len()],
}

const PRODUCTION_SCALES: [SpecimenScale; FontScale::ALL.len()] = [
    SpecimenScale {
        points: production_points(FontScale::Standard),
    },
    SpecimenScale {
        points: production_points(FontScale::Large),
    },
    SpecimenScale {
        points: production_points(FontScale::ExtraLarge),
    },
];

const fn production_points(scale: FontScale) -> [f32; TypeRole::ALL.len()] {
    [
        TypeRole::Annotation.production_points(scale),
        TypeRole::Label.production_points(scale),
        TypeRole::Body.production_points(scale),
        TypeRole::Heading.production_points(scale),
        TypeRole::Title.production_points(scale),
    ]
}

const fn scale_index(scale: FontScale) -> usize {
    match scale {
        FontScale::Standard => 0,
        FontScale::Large => 1,
        FontScale::ExtraLarge => 2,
    }
}

const fn atelier_scale_label(scale: FontScale) -> &'static str {
    match scale {
        FontScale::Standard => "S · ≈80%",
        FontScale::Large => "M · ≈100%",
        FontScale::ExtraLarge => "L · ≈125%",
    }
}

impl SpecimenScale {
    fn points(self, role: TypeRole) -> f32 {
        self.points[role_index(role)]
    }

    fn font(self, role: TypeRole, family: FontFamily) -> FontId {
        specimen_font(self.points(role), family)
    }
}

pub struct FontRasterTab {
    face: usize,
    profile: usize,
    weight: Weight,
    transfer: Transfer,
    wet: bool,
    scale: FontScale,
    scales: [SpecimenScale; FontScale::ALL.len()],
}

impl Default for FontRasterTab {
    fn default() -> Self {
        Self {
            face: PRODUCTION_FACE_INDEX,
            profile: PRODUCTION_PROFILE_INDEX,
            weight: Weight::default(),
            transfer: PRODUCTION_TRANSFER,
            wet: false,
            scale: FontScale::default(),
            scales: PRODUCTION_SCALES,
        }
    }
}

impl FontRasterTab {
    pub fn install(&self, ctx: &egui::Context) {
        install_fonts(ctx, self.weight);
    }

    pub fn apply_transfer(&self, ctx: &egui::Context) {
        install_transfer(ctx, self.transfer);
    }

    pub fn restore_production_transfer(ctx: &egui::Context) {
        install_transfer(ctx, PRODUCTION_TRANSFER);
    }

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface, global_wet: &mut bool) {
        self.wet = *global_wet;
        install_transfer(ui.ctx(), self.transfer);
        self.header(ui);
        self.controls(ui);
        *global_wet = self.wet;
        ui.add_space(10.0);
        self.target_selectors(ui);
        ui.add_space(10.0);
        self.focus_bench(ui, water);
    }
    fn header(&self, ui: &mut egui::Ui) {
        let _title = ui.label(TypeRole::Title.text("FONT RASTER ATELIER"));
        let _purpose = ui.label(TypeRole::Body.text(
            "Native egui glyph atlas → production tessellator → WGPU. Judge at actual size.",
        ));
        let _conditions = ui.label(TypeRole::Label.text(format!(
            "{} PIXELS PER POINT · {} · {} · {}",
            ui.pixels_per_point(),
            atelier_scale_label(self.scale),
            self.transfer.name(),
            if self.wet { "PRODUCTION WATER" } else { "DRY" },
        )));
        let _optics = ui.label(TypeRole::Body.text(
            "Dry isolates raster law. Production Water admits the live tooltip lift and composite.",
        ));
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let before_weight = self.weight;
        let before_transfer = self.transfer;
        let _frame = egui::Frame::new()
            .fill(chrome::SURFACE)
            .stroke(egui::Stroke::new(1.0, chrome::EDGE_STRONG))
            .inner_margin(10)
            .show(ui, |ui| {
                let _controls = ui.horizontal_wrapped(|ui| {
                    let _weight_label = ui.label(TypeRole::Label.text("WEIGHT"));
                    for weight in [Weight::Regular, Weight::Emphasis] {
                        let _response = ui.selectable_value(
                            &mut self.weight,
                            weight,
                            TypeRole::Label.text(weight.name()),
                        );
                    }
                    let _separator = ui.separator();
                    let _transfer_label = ui.label(TypeRole::Label.text("ATLAS TRANSFER"));
                    for transfer in Transfer::ALL {
                        let _response = ui.selectable_value(
                            &mut self.transfer,
                            transfer,
                            TypeRole::Label.text(transfer.name()),
                        );
                    }
                    let _separator = ui.separator();
                    let _response = ui.checkbox(&mut self.wet, "PRODUCTION WATER");
                    let _separator = ui.separator();
                    if ui
                        .button(TypeRole::Label.text("RESET PRODUCTION"))
                        .clicked()
                    {
                        *self = Self::default();
                    }
                });
            });
        if before_weight != self.weight || before_transfer != self.transfer {
            install_fonts(ui.ctx(), self.weight);
            install_transfer(ui.ctx(), self.transfer);
            ui.ctx().request_discard("Font atelier raster law changed");
        }
    }

    fn focus_bench(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let face = FACES[self.face];
        let profile = PROFILES[self.profile];
        let family = family(face, profile);
        let scale_tier = self.scale;
        let scale = &mut self.scales[scale_index(scale_tier)];
        let _frame = egui::Frame::new()
            .fill(chrome::CONTROL)
            .stroke(egui::Stroke::new(1.0, chrome::EDGE))
            .inner_margin(12)
            .show(ui, |ui| {
                let _heading = ui.horizontal(|ui| {
                    let _selection = ui.label(TypeRole::Heading.text(format!(
                        "{} · {} × {}",
                        atelier_scale_label(scale_tier),
                        face.name,
                        profile.name
                    )));
                    let _province = ui.label(
                        TypeRole::Label.text(format!("{} · {}", face.province, profile.province)),
                    );
                });
                ui.add_space(4.0);
                ui.columns(2, |columns| {
                    role_witness(&mut columns[0], family.clone(), scale, water);
                    diagnostic_witness(&mut columns[1], family.clone(), *scale);
                });
                ui.add_space(6.0);
                phase_witness(ui, family.clone(), *scale);
                ui.add_space(4.0);
                tooltip_witness(ui, family, *scale);
            });
    }

    fn target_selectors(&mut self, ui: &mut egui::Ui) {
        let before_scale = self.scale;
        let _frame = egui::Frame::new()
            .fill(chrome::SURFACE)
            .stroke(egui::Stroke::new(1.0, chrome::EDGE_STRONG))
            .inner_margin(10)
            .show(ui, |ui| {
                let _selectors = ui.horizontal(|ui| {
                    let _face_label = ui.label(TypeRole::Label.text("FACE"));
                    let _face = egui::ComboBox::from_id_salt("font-raster-face")
                        .width(230.0)
                        .height(620.0)
                        .selected_text(TypeRole::Body.text(FACES[self.face].name))
                        .show_ui(ui, |ui| {
                            for (index, face) in FACES.iter().copied().enumerate() {
                                let _choice = ui.selectable_value(
                                    &mut self.face,
                                    index,
                                    TypeRole::Body.text(face.name),
                                );
                            }
                        });
                    let _separator = ui.separator();
                    let _profile_label = ui.label(TypeRole::Label.text("RASTER LAW"));
                    let _profile = egui::ComboBox::from_id_salt("font-raster-profile")
                        .width(190.0)
                        .height(260.0)
                        .selected_text(TypeRole::Body.text(PROFILES[self.profile].name))
                        .show_ui(ui, |ui| {
                            for (index, profile) in PROFILES.iter().copied().enumerate() {
                                let _choice = ui.selectable_value(
                                    &mut self.profile,
                                    index,
                                    TypeRole::Body.text(profile.name),
                                );
                            }
                        });
                    let _separator = ui.separator();
                    let _tier_label = ui.label(TypeRole::Label.text("TYPE SCALE"));
                    for scale in FontScale::ALL {
                        let _choice = ui.selectable_value(
                            &mut self.scale,
                            scale,
                            TypeRole::Label.text(atelier_scale_label(scale)),
                        );
                    }
                });
                let _selection = ui.label(TypeRole::Label.text(format!(
                    "{} · {}",
                    FACES[self.face].province, PROFILES[self.profile].province,
                )));
            });
        if self.scale != before_scale {
            ui.ctx().request_discard("Font atelier scale tier changed");
        }
    }
}

fn tooltip_witness(ui: &mut egui::Ui, family: FontFamily, scale: SpecimenScale) {
    let label = scale.font(TypeRole::Label, family.clone());
    let body = scale.font(TypeRole::Body, family);
    let _targets = ui.horizontal_wrapped(|ui| {
        let terse = ui.label(TypeRole::Label.text("HOVER · TERSE LABEL").color(chrome::HOT));
        let _terse = terse.on_hover_text(
            RichText::new("Open settings · Ctrl+, · Il1 0OQ 8B").font(label.clone()),
        );
        let prose = ui.label(TypeRole::Label.text("HOVER · SUBSTANTIVE PROSE").color(chrome::HOT));
        let _prose = prose.on_hover_ui(move |ui| {
            ui.set_max_width(ui.spacing().tooltip_width);
            let _heading = ui.label(
                RichText::new("TAG CONTEXT · sakura_haruno")
                    .font(label)
                    .color(chrome::MUTED),
            );
            let _body = ui.add(
                egui::Label::new(
                    RichText::new(
                        "Character-tag help may include aliases, implications, and moderation notes. It remains body prose even inside a transient tooltip.",
                    )
                    .font(body),
                )
                .wrap(),
            );
        });
    });
}

fn role_witness(
    ui: &mut egui::Ui,
    family: FontFamily,
    scale: &mut SpecimenScale,
    water: &mut Surface,
) {
    let _grid = egui::Grid::new("semantic-size-witness")
        .num_columns(3)
        .spacing(egui::vec2(5.0, 3.0))
        .show(ui, |ui| {
            semantic_header(ui, "SEMANTIC ROLE", 112.0);
            semantic_header(ui, "POINTS", 84.0);
            semantic_header(ui, "WITNESS", 250.0);
            ui.end_row();

            for (index, (role, text)) in [
                (TypeRole::Annotation, "ridge 1,842 m · 03:17"),
                (TypeRole::Label, "CONFIGURATION FILE"),
                (TypeRole::Body, "No matching sessions · edit and save"),
                (TypeRole::Heading, "TRAIL CREATOR"),
                (TypeRole::Title, "CODEX WRANGLER"),
            ]
            .into_iter()
            .enumerate()
            {
                semantic_header(ui, role.name(), 112.0);
                let register = NumberInput::new(&mut scale.points[index], 8.0..=32.0, 0.05, 2)
                    .register_width(60.0)
                    .show(ui)
                    .on_hover_text("scroll by 0.05 pt · double-click register for exact entry");
                water.number_input(&register);
                let _witness = ui.label(RichText::new(text).font(scale.font(role, family.clone())));
                ui.end_row();
            }
        });
}

fn diagnostic_witness(ui: &mut egui::Ui, family: FontFamily, scale: SpecimenScale) {
    for (role, text, color) in [
        (TypeRole::Body, "Il1 0OQ 5S 2Z rn m wvw", chrome::TEXT),
        (
            TypeRole::Label,
            "() [] {} <> /\\ | ! ? : ; . ,",
            chrome::TEXT,
        ),
        (TypeRole::Body, "↶ ↷ ↗ ↔ ↕ ⚙ ♥ ✓ ✕ ⌫ ⏎ ◆ ◇", chrome::HOT),
        (
            TypeRole::Label,
            "∑ ∂ μ π √∞ ≠ ≤ ≥ · × ¬ ∧ ∨ ⊕",
            chrome::TEXT,
        ),
        (TypeRole::Body, "café naïve Ångström", chrome::MUTED),
        (
            TypeRole::Annotation,
            "0123456789 +42.75 −1032",
            chrome::MUTED,
        ),
    ] {
        let _line = ui.label(
            RichText::new(text)
                .font(scale.font(role, family.clone()))
                .color(color),
        );
    }
}

fn phase_witness(ui: &mut egui::Ui, family: FontFamily, scale: SpecimenScale) {
    let _heading =
        ui.label(TypeRole::Label.text("PHYSICAL X PHASE · 0.00 / 0.25 / 0.50 / 0.75 PIXEL"));
    let ppp = ui.pixels_per_point();
    let (rect, _response) = ui.allocate_exact_size(egui::vec2(1_150.0, 28.0), egui::Sense::hover());
    let painter = ui.painter().with_clip_rect(rect);
    for (index, phase) in [0.0_f32, 0.25, 0.5, 0.75].into_iter().enumerate() {
        let x = rect.left() + index as f32 * 280.0 + phase / ppp;
        let _bounds = painter.text(
            egui::pos2(x, rect.top()),
            egui::Align2::LEFT_TOP,
            format!("{phase:.2}px · Il1 EDIT 012 ↗"),
            scale.font(TypeRole::Body, family.clone()),
            chrome::TEXT,
        );
    }
}

fn semantic_header(ui: &mut egui::Ui, text: &str, width: f32) {
    let (rect, _response) = ui.allocate_exact_size(egui::vec2(width, 24.0), egui::Sense::hover());
    let _plate = ui.painter().rect(
        rect,
        1.0,
        chrome::SURFACE,
        egui::Stroke::new(1.0, chrome::EDGE_STRONG),
        egui::StrokeKind::Inside,
    );
    let _text = ui.painter().text(
        rect.left_center() + egui::vec2(6.0, 0.0),
        egui::Align2::LEFT_CENTER,
        text,
        TypeRole::Label.proportional(ui.style()),
        chrome::MUTED,
    );
}

const fn role_index(role: TypeRole) -> usize {
    match role {
        TypeRole::Annotation => 0,
        TypeRole::Label => 1,
        TypeRole::Body => 2,
        TypeRole::Heading => 3,
        TypeRole::Title => 4,
    }
}

#[allow(
    clippy::disallowed_methods,
    reason = "the atelier is the deliberate numerical escape for type-scale research"
)]
fn specimen_font(points: f32, family: FontFamily) -> FontId {
    FontId::new(points, family)
}

fn family(face: Face, profile: RasterProfile) -> FontFamily {
    FontFamily::Name(format!("atelier:{}:{}", face.slug, profile.slug).into())
}

fn install_fonts(ctx: &egui::Context, weight: Weight) {
    let mut fonts = chrome::production_font_definitions();
    let production_proportional = fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .clone();
    for profile in PROFILES {
        for face in FACES {
            let key = insert_face(
                &mut fonts,
                &format!("atelier:face:{}:{}", face.slug, profile.slug),
                match weight {
                    Weight::Regular => face.regular,
                    Weight::Emphasis => face.emphasis,
                },
                *profile,
            );
            let stack = if weight == Weight::Regular
                && face.slug == FACES[PRODUCTION_FACE_INDEX].slug
                && profile.slug == PROFILES[PRODUCTION_PROFILE_INDEX].slug
            {
                production_proportional.clone()
            } else {
                vec![key]
            };
            let _old = fonts.families.insert(family(*face, *profile), stack);
        }
    }
    ctx.set_fonts(fonts);
}

fn insert_face(
    fonts: &mut FontDefinitions,
    key: &str,
    bytes: &'static [u8],
    profile: RasterProfile,
) -> String {
    let key = key.to_owned();
    let data = FontData::from_static(bytes).tweak(profile.tweak());
    let _old = fonts.font_data.insert(key.clone(), Arc::new(data));
    key
}

fn install_transfer(ctx: &egui::Context, transfer: Transfer) {
    ctx.all_styles_mut(|style| {
        style.visuals.text_options.color_transfer_function = transfer.law();
    });
}
