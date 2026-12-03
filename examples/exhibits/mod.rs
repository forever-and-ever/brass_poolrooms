use brass_poolrooms::{
    chrome::{
        self, Checkbox, CornerClose, Coupled, CouplingGap, DateReels, DateSpool, DragHandle,
        ForgePin, GregorianDay, Keycap, LabelSide, LonginusCursor, MechanismSize, MnemonicText,
        Monoglyph, MonoglyphFinish, NumberInput, Rail, ScrewScroll, Section, SortDetent,
        SortToggle, Symbol, TypeRole, WheelPlane,
    },
    egui::{self, Color32, CustomCursorImage, Pos2},
    water::Surface,
};

/// An exhibit's title and law, as a gallery of its own heads it.
fn heading(ui: &mut egui::Ui, title: &str, law: &str, gap: f32) {
    let _title = ui.label(chrome::title(title));
    let _law = ui.label(chrome::muted(law));
    ui.add_space(gap);
}

#[derive(Default)]
pub struct Typography;

impl Typography {
    pub const LAW: &'static str = "semantic hierarchy · hidden metrics · annotation is never prose";

    pub fn show(&mut self, ui: &mut egui::Ui) {
        heading(ui, "APPLICATION TYPE ROLES", Self::LAW, 16.0);
        self.body(ui);
    }

    pub fn body(&mut self, ui: &mut egui::Ui) {
        for role in TypeRole::ALL {
            let _row = ui.horizontal(|ui| {
                let _name = ui.add_sized(
                    [112.0, 22.0],
                    egui::Label::new(chrome::eyebrow(role.name())),
                );
                let _sample = ui.label(role.text(match role {
                    TypeRole::Annotation => "supplementary spatial mark",
                    TypeRole::Label => "terse attached identifier or metadata",
                    TypeRole::Body => "controls, values, status, instructions, and prose",
                    TypeRole::Heading => "A SURFACE WITHIN THE APPLICATION",
                    TypeRole::Title => "A SUBSTANTIAL PANE",
                }));
            });
        }
    }
}

#[derive(Default)]
pub struct Scrolls;

impl Scrolls {
    pub const LAW: &'static str =
        "30° helix · captive bronze nut · six-cove welded handwheels · fixed gauge";

    pub fn show(&mut self, ui: &mut egui::Ui) {
        heading(ui, "LEAD-SCREW SCROLL TRANSPORT", Self::LAW, 16.0);
        self.body(ui);
    }

    pub fn body(&mut self, ui: &mut egui::Ui) {
        let _pair = ui.horizontal_top(|ui| {
            scroll_column(ui, "short-ledger", "SHORT LEDGER · FAST SHAFT", 14);
            ui.add_space(20.0);
            scroll_column(ui, "long-ledger", "LONG LEDGER · SLOW SHAFT", 140);
        });
    }
}

fn scroll_column(ui: &mut egui::Ui, id: &'static str, caption: &'static str, rows: usize) {
    let _column = ui.vertical(|ui| {
        ui.set_width(350.0);
        let _caption = ui.label(chrome::eyebrow(caption));
        ui.add_space(5.0);
        let _scroll = ScrewScroll::vertical()
            .id_salt(id)
            .max_width(350.0)
            .max_height(230.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_min_width(326.0);
                for row in 1..=rows {
                    let _entry = egui::Frame::new()
                        .fill(if row % 2 == 0 {
                            chrome::SURFACE
                        } else {
                            chrome::CONTROL
                        })
                        .stroke(egui::Stroke::new(1.0_f32, chrome::EDGE))
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.set_min_width(308.0);
                            let _label = ui.label(chrome::muted(format!(
                                "LEDGER PLATE {row:03} · BRONZE STOCK"
                            )));
                        });
                    ui.add_space(3.0);
                }
            });
    });
}

pub struct Closures {
    open: [bool; 3],
}

impl Default for Closures {
    fn default() -> Self {
        Self { open: [true; 3] }
    }
}

impl Closures {
    pub const LAW: &'static str =
        "corner-bisected socket · die-sunk X · sprung swept-volume coupling";

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        heading(ui, "CORNER CLOSURE", Self::LAW, 18.0);
        self.body(ui, water);
    }

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _gauges = ui.horizontal_top(|ui| {
            for (index, (size, open)) in MechanismSize::ALL
                .into_iter()
                .zip(&mut self.open)
                .enumerate()
            {
                let _gauge = ui.vertical(|ui| {
                    let close_die = CornerClose::new().size(size);
                    let name = match size {
                        MechanismSize::Small => "SMALL",
                        MechanismSize::Medium => "MEDIUM",
                        MechanismSize::Large => "LARGE",
                    };
                    let _name = ui.label(chrome::eyebrow(name));
                    if *open {
                        ui.add_space(close_die.headroom());
                        let margin = egui::Margin::symmetric(10, 8);
                        let pane = egui::Frame::new()
                            .fill(chrome::SURFACE)
                            .stroke(egui::Stroke::new(1.0_f32, chrome::EDGE_STRONG))
                            .inner_margin(margin)
                            .show(ui, |ui| {
                                ui.set_min_width(184.0);
                                let _heading = close_die.guarded_header(ui, margin, |ui| {
                                    ui.label(chrome::eyebrow("PRESSURE VESSEL 07"))
                                });
                                ui.add_space(5.0);
                                let _reading =
                                    ui.label(chrome::section_title("NOMINAL · 2.41 bar"));
                            });
                        let close = close_die
                            .show(ui, pane.response.rect, ("gallery-close", index))
                            .on_hover_text("close pane");
                        water.corner_close(&close);
                        if close.clicked() {
                            *open = false;
                        }
                        let _telemetry = ui.label(chrome::muted(format!(
                            "CROWN Z · {:+06.2} pt",
                            close.elevation()
                        )));
                    } else {
                        let _sealed = ui.label(chrome::muted("PANE WITHDRAWN"));
                        let restore = Monoglyph::symbol(Symbol::Restore)
                            .size(size)
                            .show(ui)
                            .on_hover_text("restore pane");
                        water.monoglyph(&restore);
                        if restore.clicked() {
                            *open = true;
                        }
                    }
                });
                if index + 1 < MechanismSize::ALL.len() {
                    ui.add_space(12.0);
                }
            }
        });
    }
}

#[derive(Default)]
pub struct Handles;

impl Handles {
    pub const LAW: &'static str = "knurled friction pad · rigid bail · optional sprung bail hinge";

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        heading(ui, "DRAG HANDLES · TWIN-TIE ASSEMBLIES", Self::LAW, 20.0);
        self.body(ui, water);
    }

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _friction = ui.horizontal(|ui| {
            let assembly = Coupled::horizontal_with_gap(
                ui,
                CouplingGap::MINIMUM,
                |ui| {
                    DragHandle::friction_pad()
                        .size(MechanismSize::Small)
                        .show(ui)
                },
                |ui| {
                    Coupled::horizontal_with_gap(
                        ui,
                        CouplingGap::MINIMUM,
                        |ui| {
                            Monoglyph::symbol(Symbol::Remove)
                                .size(MechanismSize::Small)
                                .show(ui)
                        },
                        |ui| Monoglyph::new('▣').size(MechanismSize::Small).show(ui),
                    )
                },
            );
            water.drag_handle(&assembly.left);
            water.monoglyph(&assembly.right.left);
            water.monoglyph(&assembly.right.right);
            let _telemetry = ui.label(chrome::muted(
                "SMALL FRICTION PAD · 10×20 pt · RIGID · 2 pt TIES",
            ));
        });
        ui.add_space(10.0);

        bail_exhibit(
            ui,
            water,
            "MEDIUM RIGID BAIL",
            MechanismSize::Medium,
            CouplingGap::new(4.5),
            DragHandle::rigid_bail,
        );
        ui.add_space(10.0);
        bail_exhibit(
            ui,
            water,
            "LARGE FOLDING BAIL",
            MechanismSize::Large,
            CouplingGap::STANDARD,
            DragHandle::folding_bail,
        );
        ui.add_space(10.0);
    }
}

#[derive(Default)]
pub struct Pins;

impl Pins {
    pub const LAW: &'static str =
        "coordinate-fixed shaft · raised spherical grip · large die owns the native pin cursor";

    pub fn show(&mut self, ui: &mut egui::Ui) {
        heading(ui, "FORGE PINS", Self::LAW, 16.0);
        self.body(ui);
    }

    pub fn body(&mut self, ui: &mut egui::Ui) {
        let _gauges = ui.horizontal(|ui| {
            for size in MechanismSize::ALL {
                let _gauge = ui.allocate_ui_with_layout(
                    egui::vec2(158.0, 98.0),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        let (rect, _space) =
                            ui.allocate_exact_size(egui::vec2(158.0, 72.0), egui::Sense::hover());
                        let anchor = egui::pos2(rect.center().x, rect.bottom() - 8.0);
                        let pin = ForgePin::new(anchor).size(size);
                        let pin = match size {
                            MechanismSize::Small => pin,
                            MechanismSize::Medium => pin.inscription("12"),
                            MechanismSize::Large => pin.inscription("128"),
                        };
                        let id = ui.make_persistent_id(("forge-pin-gallery", size));
                        let response = ui.interact(pin.grip(), id, egui::Sense::drag());
                        let seized = response.dragged_by(egui::PointerButton::Primary);
                        let hot = ui
                            .input(|input| input.pointer.hover_pos())
                            .is_some_and(|pointer| pin.grip().contains(pointer));
                        if hot && size == MechanismSize::Large {
                            ui.ctx().set_cursor_image(Some(ForgePin::cursor_image()));
                        }
                        pin.paint(ui.painter(), seized || hot);
                        let name = match size {
                            MechanismSize::Small => "SMALL · BLANK",
                            MechanismSize::Medium => "MEDIUM · TEXT",
                            MechanismSize::Large => "LARGE · TEXT",
                        };
                        let _name = ui.label(chrome::eyebrow(name));
                    },
                );
            }
        });
    }
}

pub struct Symbols {
    latches: [bool; 3],
    finish_latches: [bool; MonoglyphFinish::ALL.len()],
}

impl Default for Symbols {
    fn default() -> Self {
        Self {
            latches: [false, true, false],
            finish_latches: [true; MonoglyphFinish::ALL.len()],
        }
    }
}

impl Symbols {
    pub const LAW: &'static str = "one semantic mark · one Unicode cut · one typographic die per mechanism gauge · a gap is a gauge the mark refuses";

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        heading(ui, "SYMBOLOGY ARMORY", Self::LAW, 16.0);
        self.body(ui, water);
    }

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        Self::catalogue(ui, water);
        ui.add_space(8.0);
        self.mechanics(ui, water);
    }

    /// Every symbol at every gauge that admits it.
    pub fn catalogue(ui: &mut egui::Ui, water: &mut Surface) {
        for size in MechanismSize::ALL {
            let name = match size {
                MechanismSize::Small => "SMALL",
                MechanismSize::Medium => "MEDIUM",
                MechanismSize::Large => "LARGE",
            };
            let band_width = Symbol::ALL.len().div_ceil(2);
            for (band, symbols) in Symbol::ALL.chunks(band_width).enumerate() {
                let _gauge = ui.horizontal(|ui| {
                    ui.set_min_height(size.side());
                    let _name = ui.add_sized(
                        [74.0, size.side()],
                        egui::Label::new(chrome::eyebrow(if band == 0 { name } else { "" })),
                    );
                    for &symbol in symbols {
                        if size < symbol.least_gauge() {
                            let _refused = ui.allocate_space(egui::Vec2::splat(size.side()));
                            continue;
                        }
                        let button = Monoglyph::symbol(symbol)
                            .size(size)
                            .show(ui)
                            .on_hover_text(symbol.name());
                        water.monoglyph(&button);
                    }
                });
            }
            ui.add_space(8.0);
        }
    }

    /// What a monoglyph does beyond bearing a mark: latch, lock out, and take
    /// a finish.
    pub fn mechanics(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _latches = ui.horizontal(|ui| {
            let _name = ui.add_sized(
                [74.0, MechanismSize::Large.side()],
                egui::Label::new(chrome::eyebrow("LATCH")),
            );
            for (index, size) in MechanismSize::ALL.into_iter().enumerate() {
                let button = Monoglyph::symbol(Symbol::Heart)
                    .size(size)
                    .show_latched(ui, &mut self.latches[index])
                    .on_hover_text(match size {
                        MechanismSize::Small => "SMALL LATCH",
                        MechanismSize::Medium => "MEDIUM LATCH",
                        MechanismSize::Large => "LARGE LATCH",
                    });
                water.monoglyph(&button);
                ui.add_space(8.0);
            }
        });

        ui.add_space(8.0);
        let _guarded = ui.horizontal(|ui| {
            let _name = ui.add_sized(
                [74.0, MechanismSize::Medium.side()],
                egui::Label::new(chrome::eyebrow("DISABLED")),
            );
            for symbol in [Symbol::Undo, Symbol::Redo] {
                let button = ui
                    .add_enabled_ui(false, |ui| {
                        Monoglyph::symbol(symbol)
                            .size(MechanismSize::Medium)
                            .show(ui)
                    })
                    .inner
                    .on_hover_text(symbol.name());
                water.monoglyph(&button);
            }
        });

        ui.add_space(8.0);
        let _finishes = ui.horizontal(|ui| {
            let _name = ui.add_sized(
                [74.0, MechanismSize::Medium.side()],
                egui::Label::new(chrome::eyebrow("FINISH")),
            );
            for (index, finish) in MonoglyphFinish::ALL.into_iter().enumerate() {
                let raised = Monoglyph::symbol(Symbol::Delete)
                    .finish(finish)
                    .size(MechanismSize::Medium)
                    .show(ui)
                    .on_hover_text(format!("{} RAISED", finish.name()));
                water.monoglyph(&raised);
                let latched = Monoglyph::symbol(Symbol::Delete)
                    .finish(finish)
                    .size(MechanismSize::Medium)
                    .show_latched(ui, &mut self.finish_latches[index])
                    .on_hover_text(format!("{} LATCHED", finish.name()));
                water.monoglyph(&latched);
                let _finish = ui.label(chrome::eyebrow(finish.name()));
                ui.add_space(8.0);
            }
        });
    }
}

pub struct Sorts {
    detents: [SortDetent; 3],
}

impl Default for Sorts {
    fn default() -> Self {
        Self {
            detents: [
                SortDetent::Off,
                SortDetent::Ascending,
                SortDetent::Descending,
            ],
        }
    }
}

impl Sorts {
    pub const LAW: &'static str = "fixed hollow casing · signed pointer pressure · turning shear";

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        heading(ui, "SORTING DETENTS", Self::LAW, 16.0);
        self.body(ui, water);
    }

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _gauges = ui.horizontal(|ui| {
            for (size, detent) in MechanismSize::ALL.into_iter().zip(&mut self.detents) {
                let _gauge = ui.vertical_centered(|ui| {
                    let name = match size {
                        MechanismSize::Small => "SMALL",
                        MechanismSize::Medium => "MEDIUM",
                        MechanismSize::Large => "LARGE",
                    };
                    let _name = ui.label(chrome::eyebrow(name));
                    let toggle = SortToggle::new(detent).size(size).show(ui);
                    water.sort_toggle(&toggle);
                });
                ui.add_space(30.0);
            }
        });
    }
}

#[derive(Default)]
pub struct Legends;

impl Legends {
    pub const LAW: &'static str =
        "one mnemonic underline · typed shortcut legend · inherited enabled state";

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        heading(ui, "COMMAND LEGENDS", Self::LAW, 16.0);
        self.body(ui, water);
    }

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        Self::legends(ui, water);
        ui.add_space(16.0);
        Self::sections(ui, water);
    }

    /// The legends alone, as far as the disclosures beneath them.
    pub fn legends(ui: &mut egui::Ui, water: &mut Surface) {
        let _buttons = ui.horizontal(|ui| {
            let open = MnemonicText::new("Open archive", 'O').widget_text(ui);
            let _open = ui.add(egui::Button::new(open));
            let _save = Keycap::new("Ctrl+S").show_in(ui, egui::Button::new("Save archive"));
            let _tags = Monoglyph::new('T')
                .size(MechanismSize::Small)
                .finish(MonoglyphFinish::Void)
                .show_in(ui, egui::Button::new("Tags"));
            let bare = Monoglyph::new('T')
                .size(MechanismSize::Small)
                .finish(MonoglyphFinish::Void)
                .show(ui);
            water.monoglyph(&bare);
        });
        ui.add_space(10.0);
        let _caps = ui.horizontal(|ui| {
            let _primary = Keycap::new("Ctrl+Shift+S").show(ui);
            let _function = Keycap::new("F2").show(ui);
            let _tab = Keycap::new("Ctrl+Tab").show(ui);
            let _arrows = Keycap::new("← / →").show(ui);
        });
        ui.add_space(10.0);
        let _disabled = ui.add_enabled_ui(false, |ui| {
            let _caption = ui.label(chrome::muted("DISABLED COMMAND"));
            let _cap = Keycap::new("Alt+R").show(ui);
        });
    }

    /// A section in each of its standings: active, and locked out.
    pub fn sections(ui: &mut egui::Ui, water: &mut Surface) {
        let section = Section::new("ACTIVE PANEL")
            .default_open(true)
            .active(true)
            .show(ui, "gallery-active-panel", |ui| {
                let _body = ui.label(chrome::muted(
                    "Poolrooms embodies the disclosure; application logic owns panel traversal.",
                ));
            });
        water.fold(section.wake);
        ui.add_space(8.0);
        let section = Section::new("LOCKED-OUT PANEL")
            .default_open(true)
            .locked_out("Finish or discard the active edit first.")
            .show(ui, "gallery-locked-out-panel", |ui| {
                let _body = ui.label(chrome::muted("A locked-out body must never be evaluated."));
            });
        water.fold(section.wake);
    }
}

pub struct Numbers {
    fine: f64,
    count: i32,
    upper_stop: f32,
}

impl Default for Numbers {
    fn default() -> Self {
        Self {
            fine: 0.375,
            count: 42,
            upper_stop: 1.0,
        }
    }
}

impl Numbers {
    pub const LAW: &'static str =
        "scalloped oblate wheel · exact scalar register · torsional hard stops";

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        heading(ui, "NUMERICAL THUMBWHEELS", Self::LAW, 20.0);
        self.body(ui, water);
    }

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _fine = ui.horizontal(|ui| {
            let response = NumberInput::new(&mut self.fine, -2.0..=2.0, 0.005, 3)
                .wheel_plane(WheelPlane::YZ)
                .register_width(82.0)
                .show(ui)
                .on_hover_text("scroll wheel · double-click register for exact entry");
            water.number_input(&response);
            let _legend = ui.label(chrome::muted("YZ · f64 · −2…2 · QUANTUM 0.005 · 3 PLACES"));
        });

        ui.add_space(12.0);
        let _integer = ui.horizontal(|ui| {
            let response = NumberInput::new(&mut self.count, 0..=99, 1, 0)
                .wheel_plane(WheelPlane::XZ)
                .register_width(62.0)
                .show(ui)
                .on_hover_text("scroll wheel · double-click register for exact entry");
            water.number_input(&response);
            let _legend = ui.label(chrome::muted("XZ · i32 · 0…99 · QUANTUM 1 · INTEGER"));
        });

        ui.add_space(12.0);
        let _limit = ui.horizontal(|ui| {
            let response = NumberInput::new(&mut self.upper_stop, -1.0..=1.0, 0.1, 1)
                .wheel_plane(WheelPlane::YZ)
                .show(ui)
                .on_hover_text("scroll upward against the upper hard stop");
            water.number_input(&response);
            let contact = response
                .refusal()
                .map_or("ARMED", |strike| match strike.bound() {
                    chrome::NumberBound::Minimum => "LOWER STOP",
                    chrome::NumberBound::Maximum => "UPPER STOP",
                });
            let _legend = ui.label(chrome::muted(format!("LIMIT REFUSAL · −1…1 · {contact}")));
        });

        ui.add_space(8.0);
        let _instruction = ui.label(chrome::eyebrow(
            "HOVER A WHEEL TO SCROLL · DOUBLE-CLICK A REGISTER TO TYPE",
        ));
    }
}

fn bail_exhibit(
    ui: &mut egui::Ui,
    water: &mut Surface,
    name: &str,
    size: MechanismSize,
    gap: CouplingGap,
    forge: fn() -> DragHandle,
) {
    let _row = ui.horizontal(|ui| {
        let assembly = Coupled::horizontal_with_gap(
            ui,
            gap,
            |ui| forge().size(size).show(ui),
            |ui| {
                Coupled::horizontal_with_gap(
                    ui,
                    gap,
                    |ui| Monoglyph::symbol(Symbol::Remove).size(size).show(ui),
                    |ui| Monoglyph::new('▣').size(size).show(ui),
                )
            },
        );
        water.drag_handle(&assembly.left);
        water.monoglyph(&assembly.right.left);
        water.monoglyph(&assembly.right.right);
        let side = size.side() as u8;
        let _telemetry = ui.label(chrome::muted(format!(
            "{name} · {side}×{side} pt · {:.1} pt TIES · {:05.1}° · DRAG {:+05.1},{:+05.1}",
            gap.points(),
            assembly.left.angle().to_degrees(),
            assembly.left.drag_delta().x,
            assembly.left.drag_delta().y,
        )));
    });
}

pub struct Sliders {
    free: u16,
    barred: u16,
    ceiling: u16,
}

impl Default for Sliders {
    fn default() -> Self {
        Self {
            free: 4,
            barred: 4,
            ceiling: 6,
        }
    }
}

impl Sliders {
    pub const LAW: &'static str =
        "drag, click or wheel · offset slider-crank · swept-volume water coupling";

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        heading(ui, "POOLROOMS SLIDER", Self::LAW, 24.0);
        self.body(ui, water);
    }

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _label = ui.horizontal(|ui| {
            let _name = ui.label(chrome::eyebrow("UNRESTRICTED TRAVEL · SIX STATIONS"));
            let _value = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(chrome::muted(format!("{}", self.free)))
            });
        });
        let rail = Rail::new(&mut self.free, 0..=10)
            .detents(6)
            .wheel()
            .width(ui.available_width())
            .show(ui);
        water.rail(&rail);

        ui.add_space(28.0);
        let _label = ui.horizontal(|ui| {
            let _name = ui.label(chrome::eyebrow("DYNAMIC ADMISSIBLE TRAVEL"));
            let _value = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(chrome::muted(format!(
                    "{}  ∈  0..{}",
                    self.barred, self.ceiling
                )))
            });
        });
        let rail = Rail::new(&mut self.barred, 0..=10)
            .allowed(0..=self.ceiling)
            .detents(11)
            .wheel()
            .width(ui.available_width())
            .show(ui);
        water.rail(&rail);

        ui.add_space(15.0);
        let _gate = ui.horizontal(|ui| {
            let _caption = ui.label(chrome::muted("external stop"));
            let decrement = Monoglyph::symbol(Symbol::Decrement).show(ui);
            water.monoglyph(&decrement);
            if decrement.clicked() {
                self.ceiling = self.ceiling.saturating_sub(1);
            }
            let increment = Monoglyph::symbol(Symbol::Increment).show(ui);
            water.monoglyph(&increment);
            if increment.clicked() {
                self.ceiling = self.ceiling.saturating_add(1).min(10);
            }
        });
    }
}

pub struct Checkboxes {
    live: [bool; 3],
    locked_out: [bool; 3],
}

impl Default for Checkboxes {
    fn default() -> Self {
        Self {
            live: [false, false, true],
            locked_out: [false, true, false],
        }
    }
}

impl Checkboxes {
    pub const LAW: &'static str =
        "three forged gauges · fixed Lockout Grille stock · stiff spring · swept-volume coupling";

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        heading(ui, "LATCHING PLUNGERS", Self::LAW, 23.0);
        self.body(ui, water);
    }

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _live = ui.label(chrome::eyebrow("LIVE MECHANISMS"));
        ui.add_space(5.0);
        let live_z = ui.horizontal(|ui| {
            let bare = Checkbox::without_text(&mut self.live[0])
                .size(MechanismSize::Small)
                .show(ui);
            water.checkbox(&bare);
            ui.add_space(24.0);
            let intake = Checkbox::new(&mut self.live[1], "INTAKE PUMP")
                .size(MechanismSize::Medium)
                .show(ui);
            water.checkbox(&intake);
            ui.add_space(36.0);
            let return_pump = Checkbox::new(&mut self.live[2], "RETURN PUMP")
                .label_side(LabelSide::Left)
                .size(MechanismSize::Large)
                .show(ui);
            water.checkbox(&return_pump);
            [
                bare.elevation(),
                intake.elevation(),
                return_pump.elevation(),
            ]
        });
        let _telemetry = ui.label(chrome::muted(format!(
            "LIVE CROWN Z · BARE {:+06.2} · INTAKE {:+06.2} · RETURN {:+06.2} pt",
            live_z.inner[0], live_z.inner[1], live_z.inner[2]
        )));

        ui.add_space(18.0);
        let _locked_out = ui.label(chrome::eyebrow("LOCKED OUT · STATE REMAINS VISIBLE"));
        ui.add_space(5.0);
        let _row = ui.horizontal(|ui| {
            let _small = ui.vertical(|ui| {
                let _label = ui.label(chrome::muted("SMALL · 2×2 · OFF"));
                let _lockout = ui.add_enabled_ui(false, |ui| {
                    Checkbox::without_text(&mut self.locked_out[0])
                        .size(MechanismSize::Small)
                        .show(ui)
                });
            });
            ui.add_space(28.0);
            let _medium = ui.vertical(|ui| {
                let _label = ui.label(chrome::muted("MEDIUM · 3×3 · ON"));
                let _lockout = ui.add_enabled_ui(false, |ui| {
                    Checkbox::without_text(&mut self.locked_out[1])
                        .size(MechanismSize::Medium)
                        .show(ui)
                });
            });
            ui.add_space(28.0);
            let _large = ui.vertical(|ui| {
                let _label = ui.label(chrome::muted("LARGE · 4×4 · OFF"));
                let _lockout = ui.add_enabled_ui(false, |ui| {
                    Checkbox::without_text(&mut self.locked_out[2])
                        .size(MechanismSize::Large)
                        .show(ui)
                });
            });
        });
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Day(i32, u32, u32);

impl GregorianDay for Day {
    fn ymd(self) -> (i32, u32, u32) {
        (self.0, self.1, self.2)
    }

    fn from_ymd(year: i32, month: u32, day: u32) -> Self {
        Self(year, month, day)
    }
}

pub struct Dates {
    values: [Day; 5],
    cassette_loaded: bool,
}

impl Default for Dates {
    fn default() -> Self {
        Self {
            values: [Day(2026, 7, 20); 5],
            cassette_loaded: false,
        }
    }
}

impl Dates {
    pub const LAW: &'static str =
        "rigid reel banks · explicit width · optionality belongs to the application";

    pub fn show(&mut self, ui: &mut egui::Ui, water: &mut Surface, id: impl egui::AsIdSalt) {
        heading(ui, "DATE TRANSPORT", Self::LAW, 22.0);
        self.body(ui, water, id);
    }

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface, id: impl egui::AsIdSalt) {
        let spool = DateSpool::new(&mut self.values[0], 2005..=2027)
            .label("FULL DATE · EXPLICIT 360 pt")
            .width(360.0)
            .show(ui, (&id, "all"));
        water.date_spool(&spool);

        ui.add_space(18.0);
        let _banks = ui.horizontal_top(|ui| {
            let year = DateReels::YEAR;
            let spool = DateSpool::new(&mut self.values[1], 2005..=2027)
                .label("YEAR")
                .reels(year)
                .width(year.minimum_width())
                .show(ui, (&id, "year"));
            water.date_spool(&spool);

            let year_month = DateReels::YEAR_MONTH;
            let spool = DateSpool::new(&mut self.values[2], 2005..=2027)
                .label("YEAR · MONTH")
                .reels(year_month)
                .width(year_month.minimum_width())
                .show(ui, (&id, "year-month"));
            water.date_spool(&spool);

            let month_day = DateReels::MONTH_DAY;
            let spool = DateSpool::new(&mut self.values[3], 2005..=2027)
                .label("MONTH · DAY")
                .reels(month_day)
                .width(month_day.minimum_width())
                .show(ui, (&id, "month-day"));
            water.date_spool(&spool);
        });

        ui.add_space(18.0);
        let cassette = if self.cassette_loaded {
            "INSERTED"
        } else {
            "WITHDRAWN"
        };
        let _optional = ui.label(chrome::eyebrow(format!(
            "APPLICATION-OWNED OPTIONALITY · {cassette} CASSETTE"
        )));
        ui.add_space(5.0);
        let _assembly = ui.horizontal_top(|ui| {
            let present = Checkbox::new(&mut self.cassette_loaded, "CASSETTE PRESENT").show(ui);
            water.checkbox(&present);
            ui.add_space(24.0);

            let reels = DateReels::YEAR_MONTH;
            let caption = if self.cassette_loaded {
                "REINSERTED RETAINED VALUE"
            } else {
                "VALUE RETAINED WHILE UNLOADED"
            };
            let spool = DateSpool::new(&mut self.values[4], 2005..=2027)
                .label(caption)
                .reels(reels)
                .loaded(self.cassette_loaded)
                .width(reels.minimum_width())
                .show(ui, (&id, "optional"));
            water.date_spool(&spool);
        });
    }
}

/// The cursors forged for the operating system to draw.
#[derive(Default)]
pub struct Cursors;

impl Cursors {
    pub const LAW: &'static str =
        "shared bronze law · native foundry projections · exact physical hotspots";

    pub fn show(&mut self, ui: &mut egui::Ui) {
        heading(ui, "NATIVE CURSOR FORGE", Self::LAW, 28.0);
        self.body(ui);
    }

    pub fn body(&mut self, ui: &mut egui::Ui) {
        let _cursors = ui.horizontal(|ui| {
            cursor_field(ui, "LONGINUS · FORK", LonginusCursor::image());
            ui.add_space(18.0);
            cursor_field(ui, "LARGE FORGE PIN", ForgePin::cursor_image());
        });
        ui.add_space(16.0);
        let _instruction = ui.label(chrome::eyebrow(
            "ENTER A BLACK FIELD TO ARM ITS NATIVE CURSOR",
        ));
    }
}

fn cursor_field(ui: &mut egui::Ui, label: &str, cursor: CustomCursorImage) {
    let _field = ui.vertical(|ui| {
        let _label = ui.label(chrome::eyebrow(label));
        ui.add_space(6.0);
        let frame = egui::Frame::new()
            .fill(chrome::CONTROL)
            .stroke(egui::Stroke::new(1.0_f32, chrome::EDGE_STRONG))
            .inner_margin(20)
            .show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(egui::Vec2::splat(320.0), egui::Sense::hover());
                let scale = rect.width() / f32::from(cursor.size[0]);
                for (index, pixel) in cursor.rgba.as_chunks::<4>().0.iter().enumerate() {
                    if pixel[3] == 0 {
                        continue;
                    }
                    let x = (index % usize::from(cursor.size[0])) as f32;
                    let y = (index / usize::from(cursor.size[0])) as f32;
                    let min = Pos2::new(rect.left() + x * scale, rect.top() + y * scale);
                    let color =
                        Color32::from_rgba_unmultiplied(pixel[0], pixel[1], pixel[2], pixel[3]);
                    let _pixel = ui.painter().rect_filled(
                        egui::Rect::from_min_size(min, egui::Vec2::splat(scale)),
                        0.0,
                        color,
                    );
                }
                if response.hovered() {
                    ui.ctx().set_cursor_image(Some(cursor));
                }
            });
        let _response = frame.response.on_hover_text("native cursor proving ground");
    });
}

/// The plate: the flat push button, as the installed style makes it.
#[derive(Default)]
pub struct Plates;

impl Plates {
    pub const LAW: &'static str = "a flat push button whose face carries text · its pressed pose is the active pose · a strike presses it from outside its own sensing";

    pub fn body(&mut self, ui: &mut egui::Ui, water: &mut Surface) {
        let _plates = ui.horizontal(|ui| {
            let strike = ui.button("Strike the next");
            chrome::tension(ui, &strike);
            let id = ui.make_persistent_id("plate-struck");
            let deploy = chrome::struck_plate(ui, id, strike.clicked(), |ui| ui.button("Deploy"));
            chrome::tension(ui, &deploy);
            for plate in [&strike, &deploy] {
                if plate.clicked() {
                    water.click(plate.rect);
                }
            }
        });
    }
}
