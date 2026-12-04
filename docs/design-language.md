# Poolrooms Design Language

How to decide what a Poolrooms mechanism looks like. `docs/glossary.md` names
the parts and `AGENTS.md` holds the hard rules. This is the reasoning behind
both, for the cases no rule reaches.

## The test

A Poolrooms control is a thing somebody made. Before drawing one, say how it
was made and installed: what was cut from which stock, with which tool, in
what order, and what holds each part where it sits. Then draw what that work
leaves visible from the front, and nothing else.

The maker is a fitter in a 1940s instrument shop, building the control panel
of a prototype computer in heavier metal than it needs. He has plate, sheet,
bar, wire and a few castings; a shear, a brake, a drill press, a lathe and a
file; rivets, screws and a welding set. He works carefully and decorates
nothing. His work is rough only where honest assembly is rough: parts are
made separately and brought together, and the places where they meet are left
as they came.

Every visible feature answers to that account. A line, an edge, a gap or a
highlight that no step of the work produced is ornament: remove it. A step
that would have left a mark, where the drawing shows none, makes the object a
rendering rather than a thing: put the mark in.

The account may cost a little. A key that stands proud may cover a stroke of
its neighbour's legend; a shadow may fall across a figure. Such an edge stays
when it comes of the making, when the operator of a real panel would meet the
same, and when it costs a careful user nothing that matters. It is never
planned and never sought, and it is not smoothed away either: legibility is
owed nearly everywhere, not everywhere at every moment.

## Working top-down

1. Say what the control decides and what the hand does to it.
2. Choose the plainest mechanism that would do that.
3. Narrate its making and its installation as steps you could hand to the
   fitter.
4. For each step, ask what it leaves to be seen from straight in front: an
   edge, a thickness, a gap, a seam, a fastener, a shadow.
5. Draw those. Strike whatever no step accounts for.

The narration is the design. Keep it beside the code that draws the part, so
that whoever changes the part changes the account first and the picture
second.

## What the work leaves behind

These follow from the test. They are the kinds of evidence to look for, not a
kit to apply: a seam drawn where nothing was bent is as false as a missing
one.

- Parts are separate. Two parts made apart meet at a gap, however fine, and
  one usually stands a little proud of the other. They never flow into each
  other.
- Stock shows how it was worked. Sheet shows its gauge at a cut edge, takes a
  radius at a bend, and closes on itself at a seam nobody welded. Plate is
  cut square, its edge barely broken. Turned work is round: a face the hand
  rests on is faintly crowned, and a rim the fingers turn is fluted.
- Something holds every part. It may be out of sight, but it must be
  imaginable. Where it shows, a fastener stands where the load is and nowhere
  else.
- An opening is finished. Where something moves through a plate, the opening
  is lined, so the moving part meets the liner and not the plate's raw edge.
- What moves has room to move, and something that stops it.
- What a moving part does has a cause that can be seen. A runner that settles
  at a station settles in something: a punch mark struck in the corner of its
  rail there. The equation of motion is that of the thing drawn. A tooth
  dropping into a narrow crater clicks; a ball in a wide notch rings. Motion
  with no visible cause is animation.

## A worked example: the toggle

1. A rectangular hole is cut in the panel.
2. The hole is lined with one strip of thin sheet, darker than any plate it
   lines, bent round three corners and closed at the fourth.
3. A faceplate is let into the lined hole, level with the panel. A rivet in
   each corner holds it to the frame behind. The rivets are flat-headed and
   darkened, and each was set hard, and drew the plate down into a dish
   round its head.
4. The aperture in the faceplate, where the lever comes through, is cut
   square, and a lining of the same sheet is driven into it, so the lever
   cannot strike the faceplate.
5. The lever is a shaft pivoted behind the middle of the aperture, with a
   yoke across its throw for the hand. The aperture is as long as the shaft
   sweeps where it passes the faceplate, and no longer.
6. Each throw is named on a plaque: a length of bare strip, stamped, and
   riveted to the panel beside the casing. The plaques are cut from one strip
   and stand together as tall as the hole. The corner of each that lies
   nearest the throw it names is drawn out to a point at that corner of the
   hole.

From the front that leaves the lips of two liners, each with three round
bends and one open seam; a gap either side of the casing, and none round the
lining, which bears on the faceplate; the square corners of each cut hole
showing behind the round bends; a faceplate bare but for a dished rivet in
each corner;
a shaft that comes up out of the dark from one place, wherever it is thrown;
a yoke and its shadow; and two plaques pointing at the corners the lever is
thrown toward. It leaves no collar and no bezel, and no fastener but the
rivets, because no step put any there. Nothing lights: the lever alone shows
which way it is thrown.

Read this for the method. A dial is not installed this way and must not grow
liners: its axle passes through a hole no wider than itself, so nothing shows
round its knob but the panel.

## The shop's economy

The fitter does not design a casing for each mechanism. He has one sheet,
and bends it round whatever hole is in front of him. He has one mesh, one
rivet, one strip for plaques. A panel reads as one shop's work because it
is.

That economy is also the code. A part the shop makes one way is one
primitive in the source, and every mechanism that needs it calls it:
`Liner`, `Grille`, `Plaque`. A mechanism that draws its own casing has, in
the shop, cast its own frame. Both are the same defect, and one question
finds both, at the bench and in review: is this a new part, or a part
already made, bent differently?

So the method has two strokes. Skeuomorphism gives each control its own
richness; then the shop's thrift takes that back down to a few stock parts.
What survives is honest twice over: nothing is drawn that was not made, and
nothing is written twice that is made once.

## Two states: the Checkbox and the toggle

Both hold one bit. They are not interchangeable.

- The toggle is the ordinary one. It is small and thrown with a flick, and
  both its throws are named: WET or DRY, FLOOD or DRAIN. It is for a setting
  changed often, changed back without thought, and cheap to get wrong.
  Toggles stand in banks.
- The Checkbox is a latching plunger: one heavy key, driven home, that stays
  there. It names one thing, which is engaged or is not: BEAST MODE, DEBUG.
  It is for a mode that changes what the whole machine does, or arms
  something, where engaging it is an event the operator should feel.
- The legend decides. Two names, two ways to be: a toggle. One name whose
  engaging is an event: a Checkbox. A pair in which one name only negates the
  other (ON and OFF) is one name; then the consequence decides.
- A Checkbox is scarce. A panel carries one or two, apart from its banks.
  Three in a row have spent what one meant; they are toggles.
- A Checkbox is not made small to fit among toggles. If it must shrink to
  fit, it was a toggle.
- Where one throw of a toggle is the live one, it is the upper.
- Neither is for an act that leaves no state, which is a Monoglyph's, nor for
  a choice among three or more, which is a runner's or a dial's. A toggle has
  two throws and no rest between them.

## The casing

One casing is made, and it is fitted everywhere. Whatever is let into the
panel goes into a hole cased with a Liner: one strip of thin dark sheet bent
round inside the hole, standing off its sides, with the faceplate or plunger
let into it across the same gap. An aperture through a faceplate takes the
same sheet, driven in flush. No mechanism has a cast frame, a bezel or a
raised rim of its own.

Production chrome still casts its casings (`build/foundry_atlas.rs`). That
is a debt against this section.

## Restraint

- A mechanism shows only its fringes. Working parts stand on edge or under
  cover. A gear train or a linkage laid flat to be admired is steampunk.
- A part whose only work is to look mechanical goes. The dial lost its buffer
  springs, its pilot jewels, its spindle cap and its index line this way, and
  then its escutcheon and its detent ring. The runner lost its racks and
  pinions, its tuning cord, its notched comb, its bedplate and its sprung
  buffers: a slider is a frame that grips two rails.
- Structure is bare metal, in the foundry's bronze. Tinted and blued steel
  read as paint. Colour belongs to enamel, where it carries meaning.
- Round glowing lights are out. One at every station reads as a submarine
  saloon.
- No light but the key light. A lamp behind a legend, a glow, a lit state is
  a last resort: it leaves the metal, and it must either disagree with the
  one light everything else was forged under or forbid forging ahead of time.
  A state is shown by where a part stands.
- No bar of colour down the side of what is chosen. It is the flat
  interface's commonest mark, and no step of the work puts it there.
- The reference is the control panel of a 1940s prototype computer in heavier
  metal, not the Nautilus.

## Lockout

Every mechanism is locked out the same way: under the plunger's Lockout
Grille, a fine welded wire mesh pillowed over the hand volume. Where two
wires cross they are welded, and the nugget is left as it cooled, dark on
the bare wire: two layers that merely pass each other are a drawing of a
mesh. A grille is
generated from two things, the outline its wires come down on and the relief
it must clear, with the wire and weld stock held fixed. A mechanism supplies
those two things. It does not get a lockout of its own design.

A grille covers one control that stands alone, and nothing else. A bank, a
menu, a section: whatever holds several controls is never caged. It is locked
out by being put away, and a cage round the lot is noise. Over a long control
the mesh thins. The wires that run its length keep their pitch, which is what
keeps a hand out; the wires across them stand further apart the longer it
runs.

It is mounted one way. It has no frame: every wire of the mesh comes down on
the mechanism's casing, where its end is beaten flat, turned down the outside
of the sheet and riveted through it. The rivet's head shows on the sheet's
inner face. A grille therefore takes no room on the panel, and fitting one
moves nothing. A mechanism with no casing has nothing to rivet to, and only
the dial is one: its grille stands on feet, each wire's end beaten into a
spade and screwed to the panel.

A slider is not locked this way. A mesh or a bar across a whole rail locks
the rail, when it is the handle that must not move; what holds a handle where
it stands is still being designed. Production chrome still runs a frame
round its grille (`build/foundry_atlas.rs`); that is a debt against this
section.

## How it is seen

- One eye, at infinity, straight in front. Sightlines are parallel (an
  orthographic view), so no part implies a vanishing point and any two parts
  can stand side by side. An upright wall is therefore never seen. Depth is
  carried by chamfers, crowned faces, round stock seen side-on, and cast
  shadows: give a part these, or it reads flat.
- The eye does not move and does not tilt. A part that rises or sinks keeps
  its size and its place; nothing grows as it nears the eye. The owner
  weighed a tilted parallel view and a point eye over each part, and refused
  both.
- Height is told by light. Everything stands under water, and the water
  absorbs: a face a little nearer the surface returns much more light than
  one a little deeper. A lifted part throws a longer shadow, a sunk one
  stands in the shadow of its casing, and a face may be dished at rest and
  crowned when lifted.
- Shading alone is presumed too little to tell a state. Pair it with a
  shadow, a change of form, or a mark. Darkening a part until it is plainly
  dead, to disable it, is the last resort, for when nothing physical will do.
- One key light, 60° above the top horizon.
- Light fails down an opening. What stands below a surface darkens with its
  depth until nothing is seen, so a part never ends at a cut edge in the
  void.
- One table of materials. A part asks for a finish or an ink by name and
  carries no colour or exposure of its own, so a change of material or of
  lighting is made once.

The foundry still forges for a point eye 80 points above each die
(`EYE_Z` in `foundry/src/lib.rs`). That is a debt against this section, not
a second law. The Atelier's experimental exhibits already forge for the
parallel eye. The production Checkbox tells its state partly by the size its
plunger is seen at, which is that debt.
