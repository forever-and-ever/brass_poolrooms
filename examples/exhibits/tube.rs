//! The Tube exhibit: a plate diagram and two traces written on one face.

use brass_poolrooms::{
    chrome::{Pen, Phosphor, Trace, Tube, TypeRole, Weight, afterglow},
    egui::{self, Align2, Pos2, Rect, Sense, pos2, vec2},
};

/// When the figure was last rewritten, in the context's seconds.
#[derive(Default)]
pub struct Tubes {
    rewritten: Option<f64>,
    picture: u64,
}

impl Tubes {
    pub fn body(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, response) = ui.allocate_exact_size(vec2(width, 360.0), Sense::click());
        let now = ui.input(|input| input.time);
        if response.clicked() {
            self.rewritten = Some(now);
            self.picture = self.picture.wrapping_add(1);
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "an age in seconds is small"
        )]
        let glow = self.rewritten.and_then(|at| afterglow((now - at) as f32));
        if glow.is_some() {
            ui.ctx().request_repaint();
        }
        let pointer = response.hover_pos();
        Tube::new(self.picture).show(ui, rect, |face| {
            let [diagram, plot] = halves(face.rect());
            figure(face, diagram, glow.unwrap_or(1.0));
            traces(face, plot, pointer);
        });
    }
}

fn halves(rect: Rect) -> [Rect; 2] {
    let middle = rect.center().x;
    [
        Rect::from_min_max(rect.min, pos2(middle, rect.max.y)).shrink(18.0),
        Rect::from_min_max(pos2(middle, rect.min.y), rect.max).shrink2(vec2(40.0, 24.0)),
    ]
}

/// Two nodes in a plate, a parent outside it, and the arrows between them.
fn figure(face: &mut brass_poolrooms::chrome::Screen<'_>, area: Rect, glow: f32) {
    let plain = Pen::new(Phosphor::Jade, Weight::Plain);
    let parent = pos2(area.center().x, area.top() + 40.0);
    let child = pos2(area.center().x, area.bottom() - 70.0);
    let plate = Rect::from_center_size(child, vec2(220.0, 110.0));
    face.ellipse(parent, vec2(70.0, 26.0), plain.intensity(glow));
    face.write(
        parent,
        Align2::CENTER_CENTER,
        "rate",
        TypeRole::Label,
        plain.intensity(glow),
    );
    face.ellipse(child, vec2(70.0, 26.0), plain);
    face.ellipse(child, vec2(64.0, 20.0), plain);
    face.write(
        child,
        Align2::CENTER_CENTER,
        "count[i]",
        TypeRole::Label,
        plain,
    );
    face.rounded(plate, 8.0, Pen::new(Phosphor::Legend, Weight::Faint));
    face.write(
        plate.left_top() + vec2(8.0, 6.0),
        Align2::LEFT_TOP,
        "i ∈ 1…30",
        TypeRole::Annotation,
        Pen::new(Phosphor::Legend, Weight::Plain),
    );
    let from = parent + vec2(0.0, 26.0);
    let to = child - vec2(0.0, 26.0);
    face.line(&[from, to], Pen::new(Phosphor::Jade, Weight::Faint));
    face.arrowhead(to, to - from, 8.0, plain);
}

/// Two traces with nested bands, a graticule, and the Reticle under the
/// pointer.
fn traces(face: &mut brass_poolrooms::chrome::Screen<'_>, plot: Rect, pointer: Option<Pos2>) {
    for step in 0..=4_u8 {
        let y = plot.top() + plot.height() * f32::from(step) / 4.0;
        face.ruling(pos2(plot.left(), y), pos2(plot.right(), y));
        face.write(
            pos2(plot.left() - 8.0, y),
            Align2::RIGHT_CENTER,
            format!("{}", 100 - 25 * u32::from(step)),
            TypeRole::Annotation,
            Pen::new(Phosphor::Legend, Weight::Plain),
        );
    }
    face.border(plot);
    let curve = |phase: f32, offset: f32| -> Vec<Pos2> {
        (0..=96_u8)
            .map(|step| {
                let t = f32::from(step) / 96.0;
                let level = 0.5 + 0.28 * (6.0 * t + phase).sin() * (1.0 - 0.5 * t) + offset;
                pos2(
                    plot.left() + t * plot.width(),
                    plot.bottom() - level * plot.height(),
                )
            })
            .collect()
    };
    for (index, phase) in [0.0_f32, 1.9].into_iter().enumerate() {
        let edges = [-0.16, -0.07, 0.0, 0.07, 0.16].map(|offset| curve(phase, offset));
        face.trace(&Trace {
            phosphor: Phosphor::trace(index),
            intensity: 1.0,
            line: &edges[2],
            inner: Some([&edges[1], &edges[3]]),
            outer: Some([&edges[0], &edges[4]]),
        });
    }
    if let Some(pointer) = pointer.filter(|pointer| plot.contains(*pointer)) {
        face.hairline(pointer.x, plot);
        let share = (pointer.x - plot.left()) / plot.width();
        let pen = Pen::new(Phosphor::Pale, Weight::Plain);
        let galley = face.letter(format!("t {:.2}", share), TypeRole::Label, pen);
        let corner = face.card(pointer.x, pointer.y, plot, galley.size());
        face.place(corner, galley);
    }
}
