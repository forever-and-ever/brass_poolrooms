//! A two-throw yoke lever in a lined aperture, with two stamped plaques.

use std::ops::Deref;

use brass_foundry::stock::{VERGE, plaque};
use egui::{self, CursorIcon, Mesh, Rect, Sense, WidgetInfo, WidgetType, pos2, vec2};

use super::{TypeRole, exact_activation, orthographic, shallow_tension};

mod baked {
    use super::super::{ForgedMesh, ForgedVertex};

    include!(concat!(env!("OUT_DIR"), "/toggle_atlas.rs"));
}

/// A two-throw lever, thrown by a click, a drag across centre, or keyboard
/// activation. Each throw is named on its own plaque. Unlike a
/// [Checkbox](super::Checkbox), it chooses between two named states.
///
/// A disabled surrounding UI bars the lever with a Lockout Grille without
/// obscuring the selected throw.
pub struct Toggle<'a> {
    upper: &'a mut bool,
    legends: [&'a str; 2],
    scale: f32,
}

impl<'a> Toggle<'a> {
    /// Bind the two throws to `upper`: `true` selects the first legend above,
    /// `false` selects the second below.
    pub const fn new(upper: &'a mut bool, legends: [&'a str; 2]) -> Self {
        Self {
            upper,
            legends,
            scale: 1.0,
        }
    }

    /// Magnify the whole assembly for the atelier's anatomy witness.
    #[doc(hidden)]
    #[cfg(feature = "foundry-atelier")]
    pub fn magnified(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// Fit and drive the toggle, then report its interaction and wake.
    pub fn show(self, ui: &mut egui::Ui) -> ToggleResponse {
        let Self {
            upper,
            legends,
            scale,
        } = self;
        let [hole_w, hole_h] = baked::HOLE;
        let mut font = TypeRole::Annotation.monospace(ui.style());
        font.size *= scale;
        let plaques =
            legends.map(|legend| orthographic::Plaque::new(ui.painter(), legend, font.clone()));
        let half = 0.5 * plaques[0].size().x.max(plaques[1].size().x) / scale + plaque::ROOM[0];
        let tall = 0.5 * hole_h + 0.25 * plaque::GAP;
        let berth = hole_w + baked::PLAQUE_BERTH;
        let pivot_y = hole_h + VERGE;
        // Reserve the locked-out shadow in either state so locking out
        // does not move whatever stands beneath the toggle.
        let room = vec2(
            hole_w + berth + 2.0 * half + VERGE + 1.0,
            pivot_y + baked::BOTTOM.max(pivot_y),
        );
        let (rect, mut response) = ui.allocate_exact_size(room * scale, Sense::click_and_drag());
        let enabled = response.enabled();
        if enabled {
            response = response.on_hover_cursor(CursorIcon::PointingHand);
            if response.clicked_by(egui::PointerButton::Primary)
                || response.drag_started_by(egui::PointerButton::Primary)
            {
                response.request_focus();
            }
        }
        let pivot = pos2(
            rect.left() + (hole_w + VERGE) * scale,
            rect.top() + pivot_y * scale,
        );
        let mut tilt = ui
            .ctx()
            .data_mut(|data| data.get_temp(response.id))
            .unwrap_or_else(|| Tilt {
                position: throw(*upper),
                velocity: 0.0,
            });
        let dragging = enabled && response.dragged_by(egui::PointerButton::Primary);
        let previous = *upper;
        if dragging {
            tilt.position =
                (tilt.position + response.drag_delta().y * 0.09 / scale).clamp(-1.15, 1.15);
            *upper = tilt.position < 0.0;
            tilt.velocity = if *upper == previous {
                0.0
            } else {
                9.0 * throw(*upper)
            };
        } else if exact_activation(ui, &response) {
            *upper = !*upper;
            tilt.velocity = 10.5 * throw(*upper);
        }
        let wake = (*upper != previous).then(|| {
            response.mark_changed();
            ToggleWake {
                rect: Rect::from_min_size(rect.min, vec2(room.x, 2.0 * pivot_y) * scale),
                direction: throw(*upper),
            }
        });
        let dt = ui
            .input(|input| input.stable_dt)
            .clamp(1.0 / 240.0, 1.0 / 24.0);
        if !dragging && tilt.advance(throw(*upper), dt) {
            ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|data| {
            let _old = data.insert_temp(response.id, tilt);
        });
        response.widget_info(|| {
            WidgetInfo::selected(
                WidgetType::Checkbox,
                enabled,
                *upper,
                format!("{} / {}", legends[0], legends[1]),
            )
        });
        shallow_tension(ui, &response);

        let mut painter = ui.painter().clone();
        if !enabled {
            painter.set_opacity(1.0);
        }
        for (index, plaque) in plaques.iter().enumerate() {
            let mesh = [baked::UPPER, baked::LOWER][index];
            let place = pivot + scale * vec2(berth + half, throw(index == 0) * tall);
            let mut assembled = Mesh::default();
            orthographic::lay(&mut assembled, mesh, place, scale, |[x, y]| {
                // The bevel, point and rivets stay with their respective ends.
                [x + x.signum() * (half - baked::PLAQUE_HALF), y]
            });
            let _shape = painter.add(assembled);
            plaque.stamp(&painter, place);
        }

        let mut assembled = Mesh::default();
        let tick = (tilt.position * baked::TICKS)
            .round()
            .clamp(-baked::LIMIT, baked::LIMIT);
        let pose = baked::LEVERS[(tick + baked::LIMIT) as usize];
        orthographic::fixed(&mut assembled, baked::FACE, pivot, scale);
        if !enabled {
            orthographic::fixed(&mut assembled, baked::GRILLE_SHADOW, pivot, scale);
        }
        orthographic::fixed(&mut assembled, pose, pivot, scale);
        if !enabled {
            orthographic::fixed(&mut assembled, baked::GRILLE, pivot, scale);
        }
        let _shape = painter.add(assembled);

        ToggleResponse { response, wake }
    }
}

fn throw(upper: bool) -> f32 {
    if upper { -1.0 } else { 1.0 }
}

#[derive(Clone, Copy)]
struct Tilt {
    position: f32,
    velocity: f32,
}

impl Tilt {
    fn advance(&mut self, target: f32, dt: f32) -> bool {
        const FREQUENCY: f32 = 34.0;
        const LOSS: f32 = 0.48;
        let h = dt * 0.5;
        for _ in 0..2 {
            let accel = -FREQUENCY * FREQUENCY * (self.position - target)
                - 2.0 * LOSS * FREQUENCY * self.velocity;
            self.velocity += accel * h;
            self.position += self.velocity * h;
        }
        if (self.position - target).abs() < 0.0015 && self.velocity.abs() < 0.004 {
            self.position = target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}

/// Interaction state and the water wake of one [Toggle] frame.
#[must_use = "the response carries both egui state and the lever's wake"]
pub struct ToggleResponse {
    response: egui::Response,
    wake: Option<ToggleWake>,
}

impl ToggleResponse {
    /// Impulse from throwing the lever across centre on this frame.
    pub const fn wake(&self) -> Option<ToggleWake> {
        self.wake
    }

    /// Attach a tooltip while retaining the mechanism's wake.
    pub fn on_hover_text(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.response = self
            .response
            .on_hover_text(super::typography::label_hover_text(text));
        self
    }

    /// Discard the wake and return the ordinary egui response.
    pub fn into_response(self) -> egui::Response {
        self.response
    }
}

impl Deref for ToggleResponse {
    type Target = egui::Response;

    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

/// Signed impulse from throwing a [Toggle] across centre.
#[derive(Clone, Copy, Debug)]
pub struct ToggleWake {
    rect: Rect,
    direction: f32,
}

impl ToggleWake {
    /// Screen-space footprint of the throw's impulse.
    pub const fn rect(self) -> Rect {
        self.rect
    }

    /// Negative for the upper throw, positive for the lower.
    pub const fn direction(self) -> f32 {
        self.direction
    }
}
