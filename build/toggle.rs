//! The toggle as installed, seen straight down at every bounded throw.

use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::Path,
};

use brass_foundry::{
    Vec3,
    materials::finish,
    stock::{Grille, Liner, cylinder_segment, cylinder_z, dish, plaque, rod},
};

use crate::orthographic::Pose;

const PLATE: [f32; 2] = [12.5, 15.5];
const PIVOT: f32 = 4.0;
const SHAFT: f32 = 1.7;
const REACH: f32 = 18.0;
const YOKE: [f32; 2] = [9.0, 3.0];
const SWEEP: f32 = 1.18 * 0.68;
const TICKS: i32 = 25;
const LIMIT: i32 = 30;
const PLAQUE_HALF: f32 = 16.0;
const PLAQUE_BERTH: f32 = 7.0;
const PLAQUE_POINT: f32 = 1.0;

pub(super) fn bake(path: &Path) -> io::Result<()> {
    let mut output = BufWriter::new(File::create(path)?);
    let casing = Liner::berthing(PLATE);
    let hole = casing.hole();
    let plate = face(casing);
    let grille = Grille::cased(casing, |x, y| {
        if x.abs() <= YOKE[0] && y.abs() <= REACH * SWEEP.sin() + YOKE[1] {
            (REACH * REACH - y * y).max(0.0).sqrt() - PIVOT + YOKE[1]
        } else {
            0.0
        }
    });
    let mut shadow = Pose::default();
    shadow.grille_shadow(&grille);
    let mut mesh = Pose::default();
    mesh.grille(&grille);
    let mut bottom = plate.bottom().max(shadow.bottom()).max(mesh.bottom());
    plate.emit(&mut output, "FACE")?;
    shadow.emit(&mut output, "GRILLE_SHADOW")?;
    mesh.emit(&mut output, "GRILLE")?;

    for (name, side) in [("UPPER", -1.0), ("LOWER", 1.0)] {
        let h = 0.5 * hole[1] - 0.25 * plaque::GAP;
        let w = PLAQUE_HALF;
        let outline = plaque::pointed(
            [w, h],
            [-w, side * h],
            [PLAQUE_POINT - PLAQUE_BERTH - w, side * h],
        );
        let mut plaque = Pose::default();
        plaque.plaque(w, &outline);
        plaque.emit(&mut output, name)?;
    }

    for (index, tick) in (-LIMIT..=LIMIT).enumerate() {
        let angle = (tick as f32 / TICKS as f32 * 0.68).clamp(-SWEEP, SWEEP);
        let pose = lever(angle);
        bottom = bottom.max(pose.bottom());
        pose.emit(&mut output, &format!("LEVER_{index}"))?;
    }
    writeln!(
        output,
        "pub(super) const LEVERS: [ForgedMesh; {}] = [",
        2 * LIMIT + 1
    )?;
    for index in 0..=2 * LIMIT {
        writeln!(output, "LEVER_{index},")?;
    }
    writeln!(output, "];")?;
    writeln!(
        output,
        "pub(super) const HOLE: [f32; 2] = [f32::from_bits(0x{:04x}_{:04x}), f32::from_bits(0x{:04x}_{:04x})];",
        hole[0].to_bits() >> 16,
        hole[0].to_bits() & 0xffff,
        hole[1].to_bits() >> 16,
        hole[1].to_bits() & 0xffff
    )?;
    writeln!(
        output,
        "pub(super) const PLAQUE_HALF: f32 = {PLAQUE_HALF:?};"
    )?;
    writeln!(
        output,
        "pub(super) const PLAQUE_BERTH: f32 = {PLAQUE_BERTH:?};"
    )?;
    writeln!(output, "pub(super) const TICKS: f32 = {:?};", TICKS as f32)?;
    writeln!(output, "pub(super) const LIMIT: f32 = {:?};", LIMIT as f32)?;
    let bits = bottom.to_bits();
    writeln!(
        output,
        "pub(super) const BOTTOM: f32 = f32::from_bits(0x{:04x}_{:04x});",
        bits >> 16,
        bits & 0xffff
    )?;
    output.flush()
}

/// Cut and line the panel, then let in a faceplate. Drive the same sheet into
/// the lever aperture; the four rivets draw the plate into a dish.
fn face(casing: Liner) -> Pose {
    let mut pose = Pose::default();
    let [wide, tall] = PLATE;
    let throat = [SHAFT + 0.5, PIVOT * SWEEP.tan() + SHAFT / SWEEP.cos() + 0.5];
    pose.face(casing, throat);
    for [across, down] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        let [x, y] = [across * (wide - 2.3), down * (tall - 2.3)];
        pose.forge(&dish(x, y, [2.0, 1.1], 0.5), finish::CAST);
        pose.forge(&cylinder_z(x, y, -0.5, 0.2, 1.1, 0.85, 12), finish::DARK);
    }
    pose
}

/// The shaft comes out of the dark from its buried pivot and carries the
/// yoke across its throw.
fn lever(angle: f32) -> Pose {
    let mut pose = Pose::default();
    let (sin, cos) = angle.sin_cos();
    let lean = |length: f32| Vec3::new(0.0, sin * length, cos * length - PIVOT);
    let tip = lean(REACH);
    let shaft = rod(&[lean(0.0), lean(PIVOT / cos), tip], SHAFT, 12);
    let [half, radius] = YOKE;
    let grip = cylinder_segment(
        Vec3::new(-half, tip.y, tip.z),
        Vec3::new(half, tip.y, tip.z),
        radius,
        radius,
        16,
    );
    pose.sink(&shaft, finish::MACHINED, 3.0);
    pose.shadow(&grip, 110);
    pose.forge(&grip, finish::MACHINED);
    pose
}
