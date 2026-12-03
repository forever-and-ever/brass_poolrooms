# Brass Poolrooms

Skeuomorphic controls and living water for egui.

Poolrooms supplies embedded typography, machined bronze chrome, mechanically
constrained controls, and a persistent GPU water surface that reacts to UI
motion. Its custom controls are the linkage-driven [`Rail`], tape-transport
[`DateSpool`], spring-latched [`Checkbox`], and momentary square [`Monoglyph`].
The corner-mounted [`CornerClose`] uses that same plunger stock with a fixed,
deeply recessed X. [`DragHandle`] supplies fixed friction pads and rigid or
folding bails for reorder gestures. The map-anchored [`ForgePin`] unifies its
shaft, spherical grip, hit region, and optional inscription. [`NumberInput`]
couples an exact scalar register to a scalloped thumbwheel. [`SortToggle`]
provides hollow, ascending, and descending detents. [`ScrewScroll`] is the
fixed-gauge scroll transport: a captive bronze nut traverses a 30° lead screw
between welded six-cove handwheels. All are machined in one fixed projection,
material, and lighting model.
The [`LonginusCursor`] is the same foundry's mirror-polished bronze bident,
compiled from coherent 3D geometry into a native cursor projection.

## Scope

Poolrooms is the independently usable low-level physical GUI substrate. It
owns how controls and surfaces are embodied: geometry, material, constrained
motion, intrinsic interaction, and displaced water. Buttons, rollers, sliders,
tiles, frames, and similar physical things belong here.

Logical application assemblies do not. Managers, menu models, storage
interactions, product layouts, and other application-scale state machines
belong to their application kit, such as Eternalist Apps. Eternalist may
compose Poolrooms; Poolrooms never depends on Eternalist. Its public API and
WebGPU gallery remain usable by applications with entirely different visual
composition.

## Component Index

| Mechanism | Contract | Water hook |
| --- | --- | --- |
| [`Rail`] | Bounded linear transport with explicit total and admissible spans, detents, focused Left/Right/Home/End input, and hovered wheel input by default | `Surface::rail` |
| [`DateSpool`] | One-to-three Gregorian tape reels with explicit width and a reel-derived rigid minimum | `Surface::date_spool` |
| [`LabelSpool`] | Named tape entries with optional selection, an empty reading position, and wheel/drag/keyboard navigation | `Surface::spool` |
| [`Checkbox`] | Three-gauge latching plunger with an optional side-selectable etched plaque and a state-transparent fixed-stock Lockout Grille | `Surface::checkbox` |
| [`Monoglyph`] | Three-gauge momentary or boolean-latching square plunger carrying one engraved scalar; [`Symbol`] supplies semantic marks and their default [`MonoglyphFinish`] | `Surface::monoglyph` |
| [`CornerClose`] | Three-gauge momentary close plunger centered on a pane corner, with a build-time modelled and self-shadowed X trench | `Surface::corner_close` |
| [`DragHandle`] | Rigid half-width friction pad, rigid square bail, or sprung folding bail on a riveted crosshatched plate | `Surface::drag_handle` |
| [`ForgePin`] | Three-gauge coordinate pin with one coherent shaft, bulb, grip region, medium/large inscription API, and native large-pin cursor | application-defined |
| [`NumberInput`] | Bounded integer or floating register with an explicit quantum, precision, exact-entry override, two wheel planes, and sprung limit refusal | `Surface::number_input` |
| [`SortToggle`] | Three-gauge sorting index with hollow, ascending, and descending detents | `Surface::sort_toggle` |
| [`ScrewScroll`] | Always-visible fixed-gauge vertical transport whose proportional bronze nut and shaft rotation share one lead law; includes virtualized fixed-height rows | none |
| [`LonginusCursor`] | Native 84-pixel fork cursor baked from the fixed-view Lance of Longinus model | application-defined |

These eleven types are the complete inventory of authored foundry mechanisms:
their projected geometry, dynamics, material response, and any displaced-water
contract live here. The other `chrome` exports are shared typography, frames,
layout, and interaction assemblies rather than custom projected mechanisms.
[`widget_gallery`](examples/widget_gallery.rs) is the living visual contract:
it keeps one legible exemplar of every material variant and interaction without
multiplying equivalent Cartesian combinations.

[`Section`] embodies the recessed disclosure used by higher-level panel
managers. Its active and focused states are physical indications only;
application logic owns panel selection and traversal. `Section::locked_out`
forcibly folds the disclosure and locks out its complete header beneath a
Lockout Grille; the mandatory reason inhabits its disabled hover explanation.
[`MnemonicText`] marks one permanent Alt glyph. [`Monoglyph::show_in`] embeds an
inert resting monoglyph inside a button; [`Keycap`] renders standalone chord
plates and compact multi-key shortcut wells.
`Monoglyph::show_latched` binds any raw or armory glyph to a boolean latch while
retaining the same foundry body and water coupling as its momentary form. The
true state seats at the deeper, darker latch register; pointer pressure retains
a further overtravel stop.
`chrome::exact_activation` refines button-like egui responses to pointer,
accessibility, or fresh unmodified Enter/Space activation and leaves modified
chords for their exact owner. Disabled controls and controls behind a modal
layer cannot activate. A strike reaches a control from outside its own sensing,
such as its command's keyboard shortcut: `Monoglyph::struck` and
`chrome::struck_plate` answer it with the same brief synthetic press as keyboard
activation and never report it as a click. These parts state a common physical
interaction language without introducing commands, menus, or navigation policy.

[`MechanismSize`] gives compatible `Checkbox`, `Monoglyph`, `CornerClose`,
`DragHandle`, `ForgePin`, and `SortToggle` dies three named gauges. Cased
mechanisms use the 20-point `Small`, 24-point `Medium`, and 32-point `Large`
values as their nominal casing and interaction height, not as a transparent
layout envelope.
Monoglyphs and bails are square; friction pads are half-width. Checkbox Lockout
Grilles retain one wire gauge while their lattices step from 2×2 through 3×3 to
4×4, and their full lockout envelopes are allocated explicitly. Forge pins have
their own map-anchored gauge geometry; medium and large bulbs admit native
centered text while small remains unlettered. Each admitted cased gauge is
independently projected and illuminated at build time.
`Monoglyph::symbol(Symbol::Add)` and the other armory constructors bind a
common action to one scalar, one semantic finish default, and the selected
foundry gauge's typography. Every nonblack mark exposes one physical pixel of
soot around its face. `Symbol::Delete` therefore selects the vermilion
`MonoglyphFinish::Danger`; `.finish(...)` may override that lookup without
re-authoring the glyph. `Symbol::Heart` likewise selects the rough deep-pink
`MonoglyphFinish::Love`. A product-specific mark may still use
`Monoglyph::new(char)` and defaults to `BrightCut`. Common add, remove, delete,
duplicate, rename, confirm, save, undo, redo, disclosure, export, visibility,
restore, help, heart, and increment/decrement marks must not be re-authored at
application call sites.
[`Coupled::horizontal`] places any two coupling-capable foundry responses at the
canonical six-point gap and runs the standard twin bronze ties behind both
casings. [`Coupled::horizontal_with_gap`] accepts a [`CouplingGap`] when dense
tool strips need shorter, still-physical ties; `CouplingGap::MINIMUM` is two
points and `CouplingGap::TIGHT` is three.

`NumberInput::new(&mut value, min..=max, quantum, precision)` leaves every
scalar policy with the caller. The bound primitive type selects integer or
floating semantics; integer registers require zero decimal places. Scrolling
the wheel advances exactly one quantum per input frame regardless of backend
unit or magnitude, and double-clicking the register admits exact text entry.

## Try It

```sh
cargo run --example widget_gallery
cargo run --example slider_gallery
cargo run --example date_spool_gallery
cargo run --example checkbox_gallery
cargo run --example corner_close_gallery
cargo run --example drag_handle_gallery
cargo run --example number_input_gallery
cargo run --example longinus_cursor_gallery
cargo run --features foundry-atelier --example atelier
```

The feature-gated **bundle of the Atelier** (`examples/atelier.rs`) holds every
exhibit this crate furnishes to the line's one Atelier: the production
exhibits the galleries above show, and the experimental mechanisms and studies
of `examples/swatch_atelier/`. Its ledger, at the head of
`examples/atelier.rs`, gives each exhibit its address,
`domain/page/exhibit`, and names the public item a production exhibit shows; an
exhibit that names none is experimental. The ontology, the rule that places an
exhibit on a page, and the address grammar are the line's, in `docs/atelier.md`
of its root.

Sent to an address, natively as its first argument and on the web as the
fragment of its location, the bundle shows that page and brings the exhibit
into view. Sent nowhere, it carries a strip of its own pages. `--ledger` prints
the ledger. A page has one Wet/Dry toggle, and an exhibit that can be locked
out has one Lockout toggle. Every experimental exhibit is forged for an eye at
infinity and takes its finishes and inks by name from one table
(`examples/swatch_atelier/materials.rs`). By source file:

- **Selectors**: one-of-n selection as two mechanisms under one contract and
  one equation of motion (a sprung hitch behind a bounded drive, a detent
  of the mechanism's own kind, water drag, and a stop at each end): the value changes the instant
  the hand decides, and the mechanism follows with its own inertia. A runner,
  for a choice that changes what the page shows, is a bronze-framed sapphire
  window sliding by friction on two plain rails, held to them by a sheet grip
  bent round each, its detent clicking into a punch mark struck in the rail's
  corner at every station: exact Snell-law bending through the crystal's rim facets
  and swept-solid wakes, across black, lamplit and bone beds, a vertical
  ladder, and a hatched "none" siding. A
  dial, for an ambient setting, is a fluted, crowned knob, riveted through
  its middle, swinging a triangular nose over the bare panel: up to six stations, each a stamped
  metal plaque of any length, its nearest corner drawn out to a point on the
  station's bearing. Both take the Lockout Grille, the
  plunger's welded wire mesh, generated for any mechanism from the outline
  its wires come down on and the relief it must clear, every wire's end
  beaten flat and screwed down outside the casing.
- **Plates & Keys**: forged 3D bronze plates (momentary, latching, semantic
  enamels, strikes, inline key-wells, 3D lockout grilles), interlocked gang
  switches, cast stepped keycaps, hinged hatch sections, universal lockout
  parity, a typewriter text aperture, and architectural hardware.
- **Switchgear**: guarded Molotov flip-cover safety switches, over-center
  yoke toggles let into lined holes, each throw named on a stamped plaque pointed at its corner of the casing, cascading drop-shutter racks, notched barrel drums, and
  dual-carriage colliding rails.
- **Instruments**: sight-glass manometers, jewelled bullseye annunciators with
  live unsettled-lease water radiators, damped edgewise galvanometers,
  rough-enamel pigment wells, and the fine positioners: a concentric vernier
  barrel over a rolling mechanical odometer, and a 2D machinist XY compound
  stage.
- **Materials**: eight-material 3D foundry specimens (Bronze, Darkened,
  Polished, Blued Steel, Verdigris Patina, Warm Bone Enamel, Oil-Rubbed Pewter,
  Domed Jewel Glass) and semantic contrast rigs.
- **Optics**: the alloy, face, light-rig, punch and S/M/L symbol-gauge
  judgment bench. Every part on it is a pressing: a crown, the mark punched
  into it and the scratches of its finishing are one surface, resolved from
  samples at device resolution under a rig of mixable lights. A mark's stems
  are fitted to the raster, its recess is blacked or enamelled, and an
  enamel is screened into a field round a proud mark.
- **Type**: the complete Computer Modern / Courier lineage, hinting,
  fractional-phase, coverage-transfer, and tooltip-optics witness.
- **Water & Cursors**: interactive submerged forcing pool, `LoadingRaft` and
  `EmptyDrain` controls, live `Chemistry` tuning, a caustic floor study, and
  the forged 3D cursor armory.

Run the native authority with
`cargo run --features foundry-atelier --example atelier -- elements/selectors#dial`,
or build its WebGPU bundle with `scripts/web-atelier build`; the line's
`scripts/atelier` serves it.

In a browser whose WebGPU adapter is a CPU renderer such as `SwiftShader`, the
bundle still opens, with every page dry and the renderer named at its head:
the dry pages stay fit for judgment, and the living water waits behind the
Wet/Dry toggle for a hardware adapter.

## Typography

`chrome::install` owns the application type scale as well as the embedded font
stack. Ordinary egui body, button, heading, monospace, and small styles are
mapped onto that scale, so most layout code makes no sizing decision at all.
When a caller must state hierarchy explicitly, it chooses a `chrome::TypeRole`;
the role's metric remains private to Poolrooms. `chrome::FontScale` admits only
Standard (nominally 100%), Large (nominally 125%), and Extra Large (nominally
150%). Applying it rebuilds semantic font identifiers before layout and glyph
rasterization; it never rescales rendered pixels. The percentages are labels,
not operators: every tier owns an independently tabulated optical metric for
every semantic role. Standard supplies the compact desktop metric, and Extra
Large remains the supported layout ceiling.

The production face is [Poolrooms Typewriter Light](assets/fonts/poolrooms/README.md):
CMU Typewriter Text Light with original, editable symbol outlines. Its raster
law uses monochrome grid hinting, fixed subpixel phase, and dark-sharp atlas
transfer. There is one embedded face and no font fallback. The `glyph-audit`
development feature refuses egui's default font bundle and gates authored Rust
literals against the production cmap. Disable egui's default features throughout
the dependency graph, including instrumentation. The font gate covers this
crate's source, examples, and build tools;
consuming applications should run `chrome::glyph_audit::check_tree` over their
source in their normal gate. Missing symbols require a deliberate substitution
or an addition to the owned glyph map. The Font Raster Atelier starts at the
production coordinates; its alternatives are counterfactual witnesses, not
application configuration.

Use the least prominent role that tells the truth. `Title` names an application
or substantial pane, `Heading` introduces a surface within it, `Body` carries
ordinary prose, controls, values, status, faults, and instructions, and `Label`
carries terse attached identifiers, metadata, field labels, and legends.
`Annotation` is reserved for supplementary marks embedded in maps, plots,
diagrams, and instruments. It may never carry prose, an action, a fault, an
instruction, or the only statement of a user-visible fact.

Typography follows the function of text, not its container. Terse tooltip text
uses `Label`; substantive hover explanations remain `Body`, regardless of
length or transience. Poolrooms mechanism responses apply `Label` as the
fallback style for unstyled `on_hover_text` content while preserving an
explicit caller-selected role. Plain egui responses have no tooltip-specific
style hook, so callers must pass role-styled text when the body default is not
correct.

Do not reduce type to make a layout fit. Shorten the copy, wrap it, disclose it,
or revise the layout. Raw `RichText::size` and `FontId` construction are
forbidden alternate scales. Map, plot, diagram, and mechanism typography whose
nominal size follows physical geometry descends through `chrome::spatial_font`;
this governed escape inherits the active accessibility scale. Typography forged
into a mechanism remains governed by that mechanism's exact gauge rather than
by `TypeRole`.

The scale is expressed in egui logical points. Diagnose an incorrect platform
`pixels_per_point` coordinate independently. The explicit font-size preference
exists for two displays with equally correct logical scaling but materially
different physical legibility; it is user intent, not monitor inference.

The combined gallery is also the browser contract:

```sh
scripts/web-gallery serve
```

Open `http://127.0.0.1:4173`. `scripts/web-gallery build` emits the deployable
static directory under Cargo's target directory. The ordinary repository check
builds and binds this exact release-mode Wasm example, so native-only drift
fails the gate. The server also uses that optimized artifact; debug Wasm is not
representative enough to serve.

The same bundle is permanently hosted at
`https://eternalist.moe/demos/brass-poolrooms/`.

For sites that cannot justify the full WebGPU renderer, Poolrooms also owns a
versioned lightweight Web Kit:

```sh
scripts/web-kit check       # rebuild and compare every projection
scripts/web-kit package     # assemble the deterministic release archive
```

It contains static floor and chrome witnesses, a finite analytic WebGL2 water
projection, and generic CSS. The floor is rendered directly from the native
WGSL; chrome is rendered through the current Rust API. Deliberate source locks
stop changes to governing Rust or WGSL until the hand-maintained browser
projection has been reviewed. Consumers pin an exact release and copy selected
assets during their build or synchronization step; no public CDN or runtime
package dependency is required. See [web-kit/README.md](web-kit/README.md).

Pass a port as `scripts/web-gallery serve 8080` or through `PORT=8080`. If that
port is occupied, the server binds an available ephemeral port and prints its
actual URL instead of dying.

Linux Chromium may require graphics acceleration plus both
`chrome://flags/#enable-unsafe-webgpu` and `chrome://flags/#enable-vulkan`; relaunch
the browser after changing either flag. The page checks for an actual adapter
before starting and refuses CPU renderers such as `SwiftShader`: the living water
is deliberately a hardware WebGPU workload.

## Use It

```toml
[dependencies]
brass_poolrooms = "0.16.3"
```

Import egui through the crate to keep its public geometry types aligned with
the renderer, then install the chrome once:

```rust
use brass_poolrooms::{chrome, egui};

let ctx = egui::Context::default();
chrome::install(&ctx);
```

For chrome without GPU water:

```toml
brass_poolrooms = { version = "0.16.3", default-features = false }
```

## Forge App Assets

`brass_foundry` is the build-time compiler behind Poolrooms' own fixed-camera
assets. Applications can give it an application-owned 3D [`Model`], select a
canonical bronze [`Charge`], and emit allocation-free Rust mesh data. The
generated mesh is included by the application and stamped through
`chrome::ForgedMesh`; lighting and projection therefore remain identical to
Poolrooms chrome without moving application-specific dies into Poolrooms.

```toml
[dependencies]
brass_poolrooms = "0.16.3"

[build-dependencies]
brass_foundry = "0.16.3"
```

The normal build boundary is `forge` followed by `emit_rust` in `build.rs`.
Bring `chrome::ForgedMesh` and `chrome::ForgedVertex` into the module that
`include!`s the emitted file, then call `ForgedMesh::stamp` for each instance.
The compiler has no third-party dependencies and performs no work at runtime.
An application die can later migrate into Poolrooms by moving its model and
bake loop; the emitted transport and paint path do not change.

## Water

Water is a post-process over the already-rasterized interface. It therefore
requires a direct egui-wgpu render graph; an eframe paint callback is too late.

1. Record geometry and interaction against a `Surface` during the UI pass.
2. Render egui into `Engine::scene_view()` while the surface is live.
3. Call `Engine::compose()` into the swapchain before submitting.
4. After submission, call `Engine::after_submit()` and honor its repaint request.

Water repaint requests are finite leases, not a frame clock. A newly hovered,
focused, moved, or released mechanism wakes its quiver; identical tension in a
later frame does not renew that wake. Application hosts must likewise stop
rendering concealed windows and suppress frame-originated continuation while
unfocused. Domain progress must be driven by workers, events, or deadlines
rather than by the water simulator.

Held local oscillators use `Surface::radiate(Radiator::point(...))`. Submit the
radiator on every UI pass while held; omission releases it through the ordinary
quiver envelope.

[`examples/support/mod.rs`](examples/support/mod.rs) is a complete minimal host,
including input, resize, surface recovery, and repaint scheduling. `egui_wgpu`
is re-exported so consumers use the exact wgpu type universe expected by the
engine.

The default `water` feature contains the simulator and compositor.
`instrumentation` adds semantic chrome anchors for deterministic UI driving:
each names a semantic path and, for a repeated mechanism such as a Section
header, its raw runtime identity, leaving the wire spelling to the driver.
Poolrooms deliberately selects no native wgpu backend for a consuming
application. The application host owns that policy and should enable only its
target's backend: Vulkan on Linux, Metal on macOS, or DX12 on Windows. The
native and WebGPU galleries select exactly their own backend as dev-only host
dependencies; Poolrooms therefore cannot smuggle alien platform machinery into
an application's binary.

The submerged mosaic is registered to the viewport by default. Applications
whose own geometry names the visible tile lattice can register the same floor
to one grout intersection and square pitch, both in egui logical points:

```rust
use brass_poolrooms::water::{Floor, FloorRegistration, Surface, Wetness};
# use brass_poolrooms::egui::{Rect, pos2};
# let basin = Rect::from_min_max(pos2(0.0, 0.0), pos2(320.0, 240.0));
# let board = basin;
# let cell_pitch = 16.0;
# let mut surface = Surface::new(Wetness::Wet);

let floor = Floor::shallow(basin)
    .registered(FloorRegistration::square(board.min, cell_pitch));
surface.set_floor(Some(floor));
```

Registration changes only the mosaic's geometry. Poolrooms retains its
material, mortar, deterministic tile variation, and refractive law.

Physical terms are fixed in the [Poolrooms glossary](docs/glossary.md).

[`Rail`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.Rail.html
[`DateSpool`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.DateSpool.html
[`LabelSpool`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.LabelSpool.html
[`Checkbox`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.Checkbox.html
[`Monoglyph`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.Monoglyph.html
[`Monoglyph::show_in`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.Monoglyph.html#method.show_in
[`MonoglyphFinish`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/enum.MonoglyphFinish.html
[`CornerClose`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.CornerClose.html
[`DragHandle`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.DragHandle.html
[`ForgePin`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.ForgePin.html
[`LonginusCursor`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.LonginusCursor.html
[`NumberInput`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.NumberInput.html
[`SortToggle`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.SortToggle.html
[`ScrewScroll`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.ScrewScroll.html
[`Section`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.Section.html
[`MnemonicText`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.MnemonicText.html
[`Keycap`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.Keycap.html
[`MechanismSize`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/enum.MechanismSize.html
[`Symbol`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/enum.Symbol.html
[`CouplingGap`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.CouplingGap.html
[`Coupled::horizontal`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.Coupled.html#method.horizontal
[`Coupled::horizontal_with_gap`]: https://docs.rs/brass_poolrooms/latest/brass_poolrooms/chrome/struct.Coupled.html#method.horizontal_with_gap
[`Model`]: https://docs.rs/brass_foundry/latest/brass_foundry/struct.Model.html
[`Charge`]: https://docs.rs/brass_foundry/latest/brass_foundry/enum.Charge.html
