//! Bake the dial's fluted knob, pointer, stops' envelope and plaques.

use std::{
    f32::consts::{PI, TAU},
    fs::File,
    io::{self, BufWriter, Write},
    path::Path,
};

use brass_foundry::{
    Model, Vec3, Vertex,
    materials::finish,
    stock::{self, Edge, Grille, plaque, plate, sphere_dome},
};

use crate::orthographic::Pose;

/// The most stations one dial carries; a longer choice belongs on a ladder.
const STATIONS: usize = 6;
/// Angle between neighbouring stations.
const PITCH: f32 = PI / 3.6;
/// Design points of the shared equation of motion per radian of knob: the
/// detent's notch, the hitch's lag and the drive's pace all turn by it.
const ARC: f32 = 40.0;
/// Daylight between a nose resting on an end station and its stop.
const CLEAR: f32 = 0.75;
/// Radii from the spindle: the dead centre inside which a hand's bearing is
/// too coarse to read, the knob's lobes, the nose's root and tip, the frame
/// of the Lockout Grille, where a plaque's point ends, and where the corner
/// it is drawn from stands.
const HUB: f32 = 4.4;
const KNOB: f32 = 16.0;
const NOSE: [f32; 2] = [12.0, 27.4];
const GUARD: f32 = 28.4;
const POINT: f32 = 32.0;
const BERTH: f32 = 39.0;
// No foot of a Lockout Grille reaches a plaque's point.
const _: () = assert!(GUARD + stock::FOOT < POINT);
/// Half-width of the nose at its root, which the knob hides, and the chamfer
/// of its flanks.
const FLANK: f32 = 6.0;
const RIDGE: f32 = 0.8;
/// The flutes round the knob's rim, and how deep each is scalloped.
const FLUTES: f32 = 12.0;
const FLUTE: f32 = 1.6;
/// Radius of the knob's crowned face, in widths of the knob, and the plan
/// width and the fall of the chamfer that breaks its rim.
const CROWNING: f32 = 8.0;
const BREAK: [f32; 2] = [1.5, 2.0];
/// The rivet that holds the knob to its axle: the radius and the depth of
/// the dish it draws the face down into, and the radius and the height of
/// its head.
const DISH: [f32; 2] = [7.0, 1.6];
const HEAD: [f32; 2] = [2.3, 1.0];
/// Heights above the panel: the nose's foot, which is the knob's too, and
/// its face; and the knob's crown.
const RISE: [f32; 2] = [0.5, 3.4];
const CROWN: f32 = 8.0;
const UP: Vec3 = Vec3::new(0.0, 0.0, 1.0);

/// The plan point at `radius` on `bearing`, raised to `height`. Bearings run
/// clockwise from straight up.
fn polar(radius: f32, bearing: f32, height: f32) -> Vec3 {
    let (sine, cosine) = bearing.sin_cos();
    Vec3::new(radius * sine, -radius * cosine, height)
}

/// Plan corners of a part swung to `bearing`, each given as its distance out
/// from the spindle and abeam of the bearing.
fn swung<const N: usize>(bearing: f32, corners: [[f32; 2]; N]) -> [[f32; 2]; N] {
    let (sine, cosine) = bearing.sin_cos();
    corners.map(|[out, abeam]| [out * sine + abeam * cosine, abeam * sine - out * cosine])
}

/// The knob, turned to `angle`: a disc whose rim is scalloped into flutes, a
/// lobe standing over the nose, whose face is crowned to a sphere `CROWNING`
/// times its width in radius and dished where the rivet was driven through
/// its middle, and whose rim is broken by a chamfer.
fn knob(angle: f32) -> Model {
    const SPOKES: usize = 144;
    const RINGS: usize = 12;
    let globe = CROWNING * 2.0 * KNOB;
    let [run, fall] = BREAK;
    let rim = |bearing: f32| KNOB - FLUTE * (0.5 - 0.5 * (FLUTES * (bearing - angle)).cos());
    // The way out through the rim, in plan.
    let out = |bearing: f32| {
        let swell = -0.5 * FLUTE * FLUTES * (FLUTES * (bearing - angle)).sin();
        let (sine, cosine) = bearing.sin_cos();
        let radius = rim(bearing);
        Vec3::new(
            radius * sine - swell * cosine,
            -radius * cosine - swell * sine,
            0.0,
        )
        .normalized()
    };
    let crowned = |radius: f32, bearing: f32| {
        let lean = radius / globe;
        let upright = (1.0 - lean * lean).sqrt();
        // The dish is steepest at the rivet and dies away into the crown.
        let spare = (1.0 - radius / DISH[0]).max(0.0);
        let outward = polar(
            lean / upright - 2.0 * DISH[1] * spare / DISH[0],
            bearing,
            0.0,
        );
        Vertex::new(
            polar(
                radius,
                bearing,
                CROWN - globe * (1.0 - upright) - DISH[1] * spare * spare,
            ),
            Vec3::new(outward.x, outward.y, 1.0).normalized(),
        )
    };
    let lip = |bearing: f32| crowned(rim(bearing) - run, bearing).position.z;
    let broken = |radius: f32, height: f32, bearing: f32| {
        Vertex::new(
            polar(radius, bearing, height),
            (out(bearing) * fall + UP * run).normalized(),
        )
    };
    // The upright wall is never seen, but it throws its share of the shadow.
    let wall =
        |height: f32, bearing: f32| Vertex::new(polar(rim(bearing), bearing, height), out(bearing));
    let mut model = Model::default();
    for spoke in 0..SPOKES {
        let [from, to] = [spoke, spoke + 1].map(|spoke| TAU * spoke as f32 / SPOKES as f32);
        for ring in 0..RINGS {
            let reach =
                |ring: usize, bearing: f32| (rim(bearing) - run) * ring as f32 / RINGS as f32;
            model.quad([
                crowned(reach(ring, from), from),
                crowned(reach(ring + 1, from), from),
                crowned(reach(ring + 1, to), to),
                crowned(reach(ring, to), to),
            ]);
        }
        model.quad([
            broken(rim(from) - run, lip(from), from),
            broken(rim(from), lip(from) - fall, from),
            broken(rim(to), lip(to) - fall, to),
            broken(rim(to) - run, lip(to), to),
        ]);
        model.quad([
            wall(lip(from) - fall, from),
            wall(RISE[0], from),
            wall(RISE[0], to),
            wall(lip(to) - fall, to),
        ]);
    }
    model
}

/// The nose repeats only at a full turn, unlike the fluted knob above it.
fn pointer(angle: f32) -> Model {
    let middle = polar(f32::midpoint(NOSE[0], NOSE[1]), angle, 0.0);
    plate(
        &swung(angle, [[NOSE[0], -FLANK], [NOSE[1], 0.0], [NOSE[0], FLANK]]),
        [middle.x, middle.y],
        RISE,
        RIDGE,
    )
}

const PHASES: usize = 12;
const STEP: f32 = TAU / (FLUTES * PHASES as f32);
const TICKS: usize = 54;
const _: () =
    assert!(TICKS as f32 * STEP > (STATIONS as f32 - 1.0) * PITCH / 2.0 + (CLEAR + 5.0) / ARC);
const PLAQUE_HALF: [f32; 2] = [16.0, 10.0];
const REACH_STEPS: usize = 112;
const REACH_STEP: f32 = 0.25;

pub(super) fn bake(out: &Path) -> io::Result<()> {
    let mut rust = BufWriter::new(File::create(out.join("dial_atlas.rs"))?);
    let mut data = BufWriter::new(File::create(out.join("dial_poses.bin"))?);
    let rivet = sphere_dome(
        0.0,
        0.0,
        CROWN - DISH[1],
        HEAD[0],
        HEAD[0],
        HEAD[1],
        4,
        12,
        true,
    );
    let mut offset = 0;
    let mut ranges = Vec::with_capacity(3 * PHASES + 1);
    // The knob's lobes are identical. Bake a single flute's rotation;
    // only the nose has to name the whole arc.
    for phase in 0..PHASES {
        let knob = knob(phase as f32 * STEP);
        let mut pose = Pose::default();
        pose.shadow(&knob, 150);
        ranges.push(offset);
        offset += pose.pack(&mut data)?;
        for [body, fastener] in [
            [finish::DARK, finish::MACHINED],
            [finish::DARK_GRIPPED, finish::GRIPPED],
        ] {
            let mut pose = Pose::default();
            pose.forge(&knob, body);
            pose.forge(&rivet, fastener);
            ranges.push(offset);
            offset += pose.pack(&mut data)?;
        }
    }
    ranges.push(offset);
    writeln!(rust, "pub(super) const RANGES: &[usize] = &[")?;
    for range in ranges {
        writeln!(rust, "0x{:04x}_{:04x},", range >> 16, range & 0xffff)?;
    }
    writeln!(rust, "];")?;
    data.flush()?;
    for tick in 0..=2 * TICKS {
        let nose = pointer((tick as f32 - TICKS as f32) * STEP);
        let mut shadow = Pose::default();
        shadow.shadow(&nose, 120);
        shadow.emit(&mut rust, &format!("NOSE_SHADOW_{tick}"))?;
        for (name, finish) in [("REST", finish::MACHINED), ("GRIPPED", finish::GRIPPED)] {
            let mut mesh = Pose::default();
            mesh.forge(&nose, finish);
            mesh.emit(&mut rust, &format!("NOSE_{name}_{tick}"))?;
        }
    }
    writeln!(rust, "pub(super) const POINTERS: &[[ForgedMesh; 3]] = &[")?;
    for tick in 0..=2 * TICKS {
        writeln!(
            rust,
            "[NOSE_SHADOW_{tick}, NOSE_REST_{tick}, NOSE_GRIPPED_{tick}],"
        )?;
    }
    writeln!(rust, "];")?;
    let grille = Grille::over(Edge::round(GUARD), |x, y| {
        let radius = x.hypot(y);
        if radius <= KNOB {
            CROWN
        } else if radius <= NOSE[1] {
            RISE[1]
        } else {
            0.0
        }
    })
    .wrought(0.0);
    let mut shadow = Pose::default();
    shadow.grille_shadow(&grille);
    let mut mesh = Pose::default();
    mesh.grille(&grille);
    shadow.emit(&mut rust, "GRILLE_SHADOW")?;
    mesh.emit(&mut rust, "GRILLE")?;

    // At a noncentral station the drawn point comes from a corner. Its die
    // depends only on that station's bearing, not on a legend's dimensions.
    for (name, bearings) in [
        ("HALF", vec![-2.5, -1.5, -0.5, 0.5, 1.5, 2.5]),
        ("WHOLE", vec![-2.0, -1.0, 1.0, 2.0]),
    ] {
        for (index, bearing) in bearings.iter().enumerate() {
            plaque_pose(*bearing * PITCH, BERTH)
                .emit(&mut rust, &format!("{name}_PLAQUE_{index}"))?;
        }
        writeln!(rust, "pub(super) const {name}: &[ForgedMesh] = &[")?;
        for index in 0..bearings.len() {
            writeln!(rust, "{name}_PLAQUE_{index},")?;
        }
        writeln!(rust, "];")?;
    }
    // A centered plaque may stand further back to clear its neighbours.
    // Bake the chamfer for each reach instead of stretching its nonparallel
    // flanks and leaving the highlights at the wrong angle.
    for step in 0..=REACH_STEPS {
        plaque_pose(0.0, BERTH + step as f32 * REACH_STEP)
            .emit(&mut rust, &format!("CENTRE_{step}"))?;
    }
    writeln!(rust, "pub(super) const CENTRE: &[ForgedMesh] = &[")?;
    for step in 0..=REACH_STEPS {
        writeln!(rust, "CENTRE_{step},")?;
    }
    writeln!(rust, "];")?;
    for (name, value) in [
        ("ARC", ARC),
        ("BERTH", BERTH),
        ("CLEAR", CLEAR),
        ("GUARD", GUARD),
        ("HUB", HUB),
        ("KNOB", KNOB),
        ("NOSE", NOSE[1]),
        ("PITCH", PITCH),
        ("POINT", POINT),
        ("STEP", STEP),
        ("REACH_STEP", REACH_STEP),
        ("HALF_X", PLAQUE_HALF[0]),
        ("HALF_Y", PLAQUE_HALF[1]),
    ] {
        float(&mut rust, name, value)?;
    }
    writeln!(rust, "#[cfg(feature = \"foundry-atelier\")]")?;
    float(&mut rust, "FLUTE", FLUTE)?;
    writeln!(rust, "#[cfg(feature = \"foundry-atelier\")]")?;
    float(&mut rust, "FLUTES", FLUTES)?;
    writeln!(rust, "pub(super) const PHASES: i32 = {PHASES};")?;
    writeln!(rust, "pub(super) const TICKS: usize = {TICKS};")?;
    writeln!(rust, "pub(super) const STATIONS: usize = {STATIONS};")?;
    rust.flush()
}

fn float(out: &mut impl Write, name: &str, value: f32) -> io::Result<()> {
    let bits = value.to_bits();
    writeln!(
        out,
        "pub(super) const {name}: f32 = f32::from_bits(0x{:04x}_{:04x});",
        bits >> 16,
        bits & 0xffff
    )
}

fn plaque_pose(bearing: f32, range: f32) -> Pose {
    let (sine, cosine) = bearing.sin_cos();
    let [wide, tall] = PLAQUE_HALF;
    let side = if bearing == 0.0 { 0.0 } else { sine.signum() };
    let rise = (-cosine).signum();
    let corner = [-side * wide, -rise * tall];
    let tip = [
        (POINT - range) * sine + corner[0],
        -(POINT - range) * cosine + corner[1],
    ];
    let outline = plaque::pointed(PLAQUE_HALF, corner, tip);
    let mut pose = Pose::default();
    pose.plaque(wide, &outline);
    pose
}
