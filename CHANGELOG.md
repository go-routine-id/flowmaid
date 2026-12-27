# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.40.3] - 2026-12-28

### Highlights

A patch release with one layout fix. No public API is added, removed or
changed, and a diagram of up to 400 nodes and edges together is drawn as
0.40.2 draws it.

- **Large diagrams with a few back edges keep their natural height**: a
  997-node flowchart with 50 links back to earlier steps is 4,994 px tall
  instead of 35,472, and is rendered in about 0.1 s instead of 1.8 s.

### Fixed

- **A few back edges no longer stretch a large flowchart, state or class
  diagram** (#151). Past 400 nodes and edges, the cycle breakers come from
  one walk in source order; when it took a back edge as a tree edge it
  turned the forward edges that close against it, so 50 back edges in a
  997-node, 50-layer graph made 350 layers. The links that go back to a
  node declared earlier are now the cycle breakers where the walk reverses
  at least twice as many and lays the graph out at least a quarter deeper.
  Lines cross less in these drawings (12,555 crossings to 2,671 on a
  100-layer graph with 3 back edges), but they are packed as tightly as
  the same graph without back edges, so some have more lines running close
  together or through a box than the stretched drawing had. Long chains
  with loops and large random graphs are drawn as before, and so is a
  diagram whose lines are not written along its flow, which can still come
  out stretched.

## [0.40.2] - 2026-11-19

### Highlights

A patch release that only adds to the API: every static drawing is byte for
byte that of 0.40.1, and every existing function returns the same values.
Only the `Debug` text differs: a `Scene` also prints two new private
fields (see Internal), which a snapshot test of `{:?}` output sees.

- **`route_partial` for ER, class and mindmap diagrams**: a drag redraws
  only what is attached to a moved box and keeps the rest of the previous
  drawing, so on large diagrams a frame costs about a sixth of a full
  `route` (ER and class) or a fifth (mindmap).
- **Picking on six more scene types**: mindmap, sequence, pie, journey,
  timeline and sankey scenes get `hit_test(x, y, tol)`, the topmost
  element under a point, tested against the shapes as they are painted.

### Added

- **`route_partial` for ER, class and mindmap diagrams** (#111).
  `er::route_partial`, `class::route_partial` and
  `mindmap::route_partial` work like the flowchart
  `scene::route_partial`: given the diagram, the new positions, a
  previous drawing (`base`) and the positions it was drawn at, they draw
  afresh only what is attached to a moved box. Every other line keeps
  its `base` drawing exactly, with its label, end glyphs and class
  cardinalities, even where a moved box now covers it (for ER and
  class, route the drop with `route` to clear that). Positions are kept
  as given. An ER or class frame's canvas grows over whatever a drag
  pushes past any of its sides (#76), so every box, line and label of
  the frame is on it, also a class line routed round the top or left,
  which a class `route`'s canvas can leave out; a mindmap frame's canvas
  is the one `mindmap::route` gives, which does not grow up or left.
  When `base` no longer matches the diagram (other counts, or an edit
  since), the result is `route`'s; after a change of direction, route
  the first frame with `route`. A class diagram takes class centres, or
  class and note centres; with a `class::scene` base of a diagram with
  notes, pass class and note centres: `scene` can place a note
  elsewhere than `route` does from class centres alone, and the frame is
  then a full `route`. `try_route_partial` returns `None` where
  `route_partial` would panic or `try_route` refuses the positions.
  `mindmap::link_ends` names a connector's two nodes.
  `cargo run --release --example drag_bench` times a one-node drag on
  large diagrams: a partial frame costs about a sixth of a full `route`
  on an ER or a class diagram of 240 boxes and 220 lines (6.2 and 11 ms
  against 41 and 71 ms) and about a fifth on a mindmap of 1,041 nodes
  (0.18 against 0.85 ms).
- **Picking on mindmap, sequence, pie, journey, timeline and sankey
  scenes** (#112). `MindScene`, `SeqScene`, `PieScene`, `JourneyScene`,
  `TimelineScene` and `SankeyScene` get `hit_test(x, y, tol)`, like
  `Scene::hit_test`: it returns the topmost element under a scene point
  (`MindHit`, `SeqHit`, `PieHit`, `JourneyHit`, `TimelineHit`,
  `SankeyHit`) by its index into the scene's own lists. It tests the
  shapes as the painters draw them, in paint order: a pie slice's
  wedge, a sankey ribbon's curved band at its real thickness, text
  boxes as the layouts measure them. A click inside a sequence frame
  (`loop`, `alt`, ...) on nothing drawn is told apart from the frame's
  border and labels, so the frame does not swallow what lies in it.
  `tol` widens lines only (such as connectors, messages, lifelines,
  borders and axes), `tol <= 0` is exact, and a point off the canvas
  picks nothing. The six hit enums are `#[non_exhaustive]`, so a `match`
  on one needs a `_` arm.

### Internal

- **Subgraphs as blocks, step 2 of 4, first part** (frames sized to their
  titles, room for labels in the gaps between blocks), behind an internal
  switch that is off: no drawing changes. It adds two private fields that
  `{:?}` prints, both `false` while the switch is off: the `Debug` text
  of a `Scene` (also inside a `ClassScene`, `ErScene` and the other
  scenes that hold one) lists `block_layout: false`, and
  `bold_title: false` for each subgraph frame.

## [0.40.1] - 2026-11-17

### Highlights

A patch release. Static drawings are byte for byte those of 0.40.0 (only a
class name with a stray dot now fails to parse), and so is every routed
drawing that stays inside the top-left margin. No public API is removed or
changed.

- **`try_route`** for flowchart and state, class, ER and mindmap scenes:
  `route` that returns `None` for positions it cannot route (a count that
  does not match the diagram, or a coordinate that is not finite or lies
  more than a million px from zero), so a host whose position list is out
  of date for a moment needs no counting rule of its own.
- **A drag past the top-left keeps every position** (flowchart, state,
  class and ER). A routed drawing that
  reaches past the top-left margin is no longer moved onto a `0 0` canvas:
  its `viewBox` starts before zero on the axis that overflows instead, so a
  dragged node stays under the pointer. The new `Scene::origin` is the
  canvas's top-left corner.
- **A declared class name with a stray dot is a parse error** naming the
  line, as in mermaid 12.2; 0.40.0 took it as a class of that name.

### Added

- **`try_route`: `route` for positions that may not fit the diagram**
  (#110). `scene::try_route`, `class::try_route`, `er::try_route` and
  `mindmap::try_route` return `None` where `route` would panic on the
  position count (one per node; for a class diagram one per class, or
  per class and note), and for a coordinate that is not finite or lies
  more than a million px from zero (routing such a position can panic or
  exhaust memory); otherwise exactly what `route` returns. A host whose
  position list is out of date for a moment (an edit added a node since
  the last drag) no longer has to copy each diagram's counting rule, and
  a mindmap's mismatch, where `mindmap::route` draws an empty scene, is
  now told apart from an empty mindmap. The `route` functions are
  unchanged.
- **`Scene::origin`**: the top-left corner of a scene's canvas, `(0, 0)`
  for every laid-out scene and negative on an axis where a routed
  drawing reaches past the top-left margin (see Fixed). Like `width` and
  `height` it only grows, so a `route_partial` frame keeps its base's.

### Fixed

- **A drag past the top-left margin no longer moves the rest of the
  drawing** (#76). `route()`, `route_partial()`, `route_sized()` and the
  class and ER `route` keep their positions, but where the routed drawing
  reached past the top-left margin the SVG moved all of it right or down
  onto a `0 0` canvas, by an amount it did not expose, so a dragged node
  lagged the pointer. Now a routed drawing that reaches past the margin,
  on either axis, keeps its coordinates on both, and the `viewBox` starts
  the margin before the drawing: before zero by the overflow, and on a
  flowchart's other axis after zero where the drawing starts further in.
  SVG user space is then scene space, so a pointer mapped through the
  `viewBox` lands on scene coordinates and a pick at a node's drawn centre
  picks it. Map through the `viewBox`, not `Scene::origin`: the origin
  keeps the furthest overflow of a chain of `route_partial` frames, so it
  can lie before the `viewBox` of a later frame. Static output is unchanged, and
  so is every routed SVG that does not reach past the top-left margin. A
  routed class diagram that reaches past it can draw a cardinality
  elsewhere, at the spot `class::card_spots` reports, and the glyph of a
  relation squeezed between two overlapping boxes can point the other
  way.
- **Class diagrams: a declared name with a stray dot is an error, as in
  mermaid.** `class A.`, `class .A`, `class A..B`, `class A...B`, `class
  A.B.`, and a dot after a name's generic, label, `:::` style or
  backtick part (`class A~T~.`, `class A["x"].`, `class A:::foo.`,
  `` class `A`.B ``), also in a `class … {` block, a `class A, B.` list
  or `<<interface>> A~T~.`, now give a parse error naming the line, as
  mermaid 12.2 does; they were taken as a class of that name. Dotted
  names mermaid takes still work (`class a.b.C`, `class A.B~T~`,
  `` class A.`B` ``, `class A.-B`), and so do dots inside a backtick
  name, generic or label (`` class `A.` ``, `class Map~a.b~`,
  `class A["x.y"]`).

### Documentation

- **Roadmap page** (`docs/ROADMAP.md`, linked from the README): what the
  drawing-quality work has shipped release by release, the subgraph
  layout in progress and its four steps, and what is listed for later.

### Internal

- **Subgraphs as blocks, step 1 of 4** (the tree of blocks, layering,
  ordering), behind an internal switch that is off: no drawing changes.

## [0.40.0] - 2026-11-11

### Highlights

Class and state follow-ups: what the phase A reviews left open. Flowchart
drawings are unchanged, and so are the other diagram types; class diagrams
change where a fan or self-relations are involved, and state diagrams only
under a drag. No public API is removed or changed.

- **Dotted class names.** `com.example.Order` is one class wherever it is
  written (`A.B --> C`, `A.B : +id int`, `note for A.B "…"`), as in
  mermaid; `..` stays the dotted line. Such names were parse errors in a
  relation, an inline member and a `note for`.
- **A plain fan of six no longer crosses itself.** Six classes into one
  hub drew 4 crossings where mermaid draws none; the six now nest a
  lane's room apart, in every direction and for every relation kind. The
  same nesting rescues other fans that kept curves.
- **Self-relations keep off a neighbour.** A class's loops are shared
  among its faces by what each sharing costs: a loop under another box
  counts before anything else, then a loop on a face where a relation
  ends, a crossing, a covered label. Over 2,132 generated class diagrams
  with loops no drawing has more loops under a box than before and 372
  have fewer crossings (4 have more). The costs are listed with the entry
  under Fixed: most fall on classes with four or more self-relations,
  some start at three, and under a drag a loop changes face more often
  whatever their number.
- **A drag inside a composite resizes no fork or join.** `route()`,
  `route_sized()` and `route_partial()` fit a bar that branches to a
  composite laid out in its own `direction` to the frame the static
  layout draws, so stretching the frame under a drag no longer stretches
  the bar.
- **`PartialEq` on the graph model** (`model::Graph`, `Node`, `Edge`,
  `Subgraph`, `SubEdge`), so a host can tell whether an edit changed the
  graph.
- **Benchmark: the 0.39.0 table stands.** 0.40.0 draws the 25 benchmark
  samples byte for byte as 0.39.0 does, and in the same time: with both
  releases timed in three alternated rounds and each sample's fastest
  round compared, 0.99x in the geometric mean (single rounds gave 0.76x
  to 1.07x, which is the box). So the README keeps the table measured on
  0.39.0 and its "about 113x faster than mermaid". Two runs of the whole
  table on 0.40.0 gave 127x and 134x on a busier box where both sides
  ran slower; that rise is the box too, not this release.

### Added

- **Class diagrams: dotted names** (`com.example.Order`, `A.B --> C`). A
  name may hold single dots, as in mermaid: `A.B` is one class called
  `A.B`, the same class in a declaration, a `class A.B { … }` block, an
  inline member (`A.B : +id int`), a relation, a `note for A.B` and a
  backtick literal. Only `..` is the dotted line (`A.B..>C` is `A.B`
  depending on `C`), and in a relation, an inline member and a `note
  for` a dot never starts or ends a name (`A.`, `.A` and `A...B` stay
  errors there, as in mermaid; a `class` declaration takes such a name
  as written, as before, where mermaid rejects it). Dotted names were
  parse errors in a relation, an inline member and a `note for`. A name
  part that is just `o` is no aggregation glyph, last in the name or
  first: `pkg.o --> B` links the class `pkg.o` and `o.A --> B` the class
  `o.A` (so do `class o.A` and `o.A : +id int`), where mermaid's lexer
  takes that `o` for the glyph and gives up on the line.
- **`PartialEq` for the graph model**: `model::Graph`, `Node`, `Edge`,
  `Subgraph` and `SubEdge` compare field by field, so two parses of one
  source are equal and a host can tell whether an edit changed the
  graph.

### Fixed

- **Class diagrams: a plain fan of six no longer crosses itself.** Six
  classes into one hub (`Svc0 --> Hub` … `Svc5 --> Hub`, or the hub out
  to six) left the two outermost relations as curves that swept across
  their neighbours' routes, 4 crossings where mermaid draws none: the
  innermost jog took the middle one of the gap's three lanes and the
  next the lane below, and the outermost — its leg into the hub right
  beside the innermost's leg out of its class — found no lane under
  both. A curve that would be a jog now joins the jogs of its gap when
  they are stacked in nesting order, so the six nest a lane's room
  apart, in every direction and for every relation kind. The new
  routes are kept only when every jog finds a place and the drawing
  then costs less than with the curve, counted at what it crosses and
  covers; a curve whose gap has no such drawing stays, on the routes
  stacked as they were without it (a wide `LR` fan with cardinalities
  keeps its staircase and the two curves round it). The same rescues
  other fans that kept curves: eleven classes into one in `LR`, each
  with a label and cardinalities (8 crossings -> 0), and of 1,949 class
  inputs tried, six diagrams of the bulk corpus (1-2 curves -> 0, 4-36
  crossings -> 0-2), with two more whose `route()` trades one curve for
  a route. In 2,784 generated fans of 12 to 40 classes (four relation
  kinds, four directions, with and without labels and cardinalities) 24
  draw better in `scene()` or `route()` and none worse. Under a drag a
  fan can trade one fault for another: of four drags of each, 214
  frames draw better and 13 mixed (the widest: an `RL` fan of 26, one
  curve and nine crossings fewer, seven more labels touched by a
  line).
- **Class diagrams: self-relations keep off a neighbour's.** A class's
  loops were placed clear of the other boxes only, so with a loop on
  each of two siblings they met in the gap between: five loops on one
  class set a label on its sibling's loop, eight unlabelled ones ran
  four deep through the sibling's loop and its label, and two siblings
  with three loops each wove them together. The loops of a class are now
  shared among its faces by what each sharing costs, counting in turn:
  the loops that would run under another box, each loop by itself (so a
  deep nest under a box costs more than a shallow one, and nothing below
  is worth a loop under a box); the clutter — a loop on a face where a
  relation ends, a crossing with a relation passing by, with a
  neighbour's loop or with the class's own loops round a corner, a label
  on a box, under a line or on another label; the boxes close by; and
  last the faces the layout prefers and the shallowest nests. The
  sharing is chosen before the relations are redrawn on the axes (their
  ends are spread round the loop ends), measured against the relations
  as the layout drew them, and once more afterwards, against the routes
  as drawn; that second time no loop moves onto a face where relations
  end. Over 2,132 generated class diagrams with loops (432 of them a
  class with three to eight loops between two siblings, with and without
  a child, labels and looped siblings; 1,700 random ones) no `scene()`
  has more loops under a box than before (21 diagrams fewer have one),
  372 have fewer line crossings and 4 more (extreme cases, such as
  eight loops on a class with relations on three faces), and of 8,528
  drags of them none has more loops under a box, 1,994 have fewer
  crossings and 61 more. Where every face of a class is taken a loop
  still goes round a relation's end — the relation leaves through the
  loop — rather than under a box. A class with more than eight loops
  keeps to two faces, as before. What it costs, as the package's
  independent review measured it:
  - A nest deeper than its face is long leaves loop ends hanging past
    the class's corners. The fault existed before and is more frequent
    now: of 4,678 generated scenes with loops, an end more than 5 px off
    its box is new in 260 and gone in 92. In 237 of the 260 a class has
    four or more loops; in the other 23 none has more than three, and
    three loops nested on the side of a class without members leave the
    outer one's ends 6 px off the box. On the 894-file class corpus 16
    scenes had such an end, now 14.
  - Labels can land on the loops of a deep nest: 47 of 9,831 scenes have
    more labels under a line, 1,407 fewer.
  - While a class is dragged a loop changes face more often, whatever
    the number of loops: 3.2 % -> 4.8 % of frames over 1,200 random
    diagrams (0.7 % -> 1.3 % in those where no class has more than one
    loop), 4.6 % -> 8.1 % over 500 loop-heavy ones, 10.9 % -> 13.8 %
    over the 432 with three to eight loops on one class, and 2.7 % ->
    3.3 % on the class corpus.
  - The review's 244 loop-heavy inputs (seven to nine loops on one class
    in most) take 10-14 % longer in total to draw, to route and to drag,
    single ones up to three times as long: eight unlabelled loops on a
    class 0.1 -> 0.3 ms to draw, and one drag frame 1.0 -> 2.3 ms.
    Ordinary class diagrams take the same time.
- **State diagrams: a drag inside a composite resizes no fork or join.**
  A bar that branches to a composite laid out in its own `direction`
  spans the composite's frame, and `route()`, `route_sized()` and
  `route_partial()` fitted it to the frame as it stood, so dragging a
  state inside the composite, which stretches the frame, stretched the
  bar too (321 -> 446 px for a state pulled 250 px along its row) —
  against the rule, since 0.34.0, that a drag never resizes a bar. Every
  builder now fits such a bar to the composite's frame as the static
  layout draws it, also a bar that branches to a plain composite holding
  one laid out in its own direction, and also `route_partial()` given a
  `base` that is not this graph's (an edge label edited since): it then
  agrees with `route()`. The frame is kept from the last layout of that
  composite on the thread (`scene()` keeps it as it draws; 32
  composites at most, the one kept longest dropped first), so a drag
  pays nothing for it: only a `route()` of a graph, or of node sizes,
  that no `scene()` or `route()` has seen since lays the composite out,
  once (a 60-state composite: 4 ms on top of that frame's 3); a diagram
  whose bars branch to more than 32 such composites lays them out on
  every `route()`. The output is the same either way. One case keeps
  `base`'s bar: `route_partial()` takes a composite none of whose
  states moved from `base` as it stands, as it takes a graph none of
  whose nodes moved, so a bar inside such a composite keeps the length
  `base` drew — also a `base` drawn for other node sizes (the
  `route_partial` docs now say so). Diagrams without such a bar are
  untouched.

### Documentation

- **State diagrams: where a composite's direction differs from
  mermaid's.** The README said the `direction` rule is mermaid's for
  state diagrams too. It is, for a composite that sets one; but a
  composite that sets none keeps the direction round it here, while
  mermaid lays it out top-down whichever way the diagram runs — as long
  as no transition crosses its border to or from one of its states and
  neither it nor a state inside it carries a note (mermaid hangs a
  note's card outside the composite, which counts there as a link
  across its border). Write `direction TB` in
  the composite for mermaid's column in a `direction LR` diagram. Unlike
  mermaid, a `direction` a composite does set also holds when it or a
  state in it carries a note.

## [0.39.0] - 2026-11-11

### Highlights

Flowchart parity phase B: B11, hops and combs. No public API is removed or
changed.

- **Crossing lines hop.** Where a level stretch of one flowchart or state
  edge crosses a plumb stretch of another, the level one steps over on a
  small arc, so both strokes stay whole: a dotted edge keeps its dots, and
  a solid edge crossed a few times no longer reads as dashed. Hops close
  together join into one bridge, flat on top. Hops are paint: `Scene`
  keeps the plain paths a host draws from, and picking follows the painted
  stroke. A crossing where a hop has no room (in a corner's rounding,
  where the arc would touch a node, a label chip or a frame's border) or
  on an edge with its own `curve:` keeps the casing's gap; one right at
  an arrowhead or at an edge's end on a node is drawn plain, as before;
  and a drawing of more than 400 edges draws its crossings as before.
- **A hub's fan is drawn as a comb.** The ends on one side of a box take
  their ports and tracks in the order of their turns, so the teeth of a
  fan nest where they crossed each other, in `scene()`, `route()` and
  `route_sized()`. A side is combed only where that leaves the drawing
  with fewer crossings and nothing else worse; what a comb cannot undo is
  listed under Changed. Under a drag `route_partial()` combs small fans
  as far as the frame's time allows and leaves a big hub's fan to
  `route()` at the drop. The edges stay separate strokes, each still
  picked and styled on its own.
- **Fewer crossings.** Over the six gated fixtures (static | routed): drawn
  crossings 428 | 494 -> 405 | 465, crossings inside fans 29 | 36 -> 9 | 13,
  defects 47 | 46 -> 46 | 44; dense-td's hub `n16` crossed itself 14 | 8
  times under its box, now 0 | 0. Over 120 generated hub fans drawn
  crossings 222 | 307 -> 103 | 136, no drawing with more. Known costs are
  listed under Changed: a comb's teeth run side by side a track apart, a
  label chip wider than the pitch can cover a neighbouring tooth, and
  `route()` takes 15 % longer on bench-75.
- **Benchmark re-measured on 0.39.0:** about 113x faster than mermaid
  12.2.0 (geometric mean over 25 diagrams), 20 of the 25 under a
  millisecond, SVG 1.5-25x smaller. The 0.38.0 run said 106x; the
  difference is the shared box, not this release: both sides ran faster
  this time (mermaid's medians 0.85x, flowmaid's 0.80x), over the 15
  flowchart and state diagrams by the same amount (0.85x and 0.84x, 73x
  in both runs). The rise comes from er, journey and gitgraph, which took
  about half their 0.38.0 time and whose code this release does not
  change. The three dense flowcharts' SVGs are about a tenth smaller
  (bench-75 65.1 -> 59.0 KB); the synthetic 200-node, 400-edge graph's
  grows from 507 to 589 KB.
- **A shorter README.** It no longer restates mermaid's syntax: each
  diagram type links to mermaid's page and lists only the supported
  subset, what is not supported yet and what flowmaid adds, and the
  differences from mermaid are gathered in one table (928 lines -> 618).

### Added

- **Quality yardstick** (`quality::Metrics`, new columns at the end of a
  row): `xhops`, the crossings drawn as hops; `fan_x`, the crossings
  between two edges that end on one side of one box where three or more
  do (`quality::FAN_MIN`); `fan_uneven`, such sides whose neighbouring
  ports are not one pitch apart (`quality::FAN_PITCH_TOL`; a side holding
  the end of an edge drawn straight across is not counted, that end stays
  where its partner lies). `Metrics::details` lists each label a stroke
  runs through (`lbl_edge`).

### Changed

- **Crossing lines hop** (report M15, §2.10). Where a level stretch of one
  flowchart or state edge crosses a plumb stretch of another, the level
  one steps over on a small semicircle — 5 px radius, wider over a thick
  or `linkStyle`-widened stroke (up to 9 px), always upwards — so both
  strokes stay whole: a dotted edge keeps its dots, and a solid edge
  crossed a few times no longer reads as dashed. Hops closer together
  than a radius (over lines under 15 px apart at the default radius) join
  into one bridge, flat on top. One rule
  for every crossing (the level line hops) was chosen over hopping
  whichever line is shorter or drawn later, and over the gaps alone,
  after comparing dense-td, dense-lr, bench-75 and fanout rendered each
  way: with gaps every third line of bench-75 came out chopped (up to 9
  cuts on one line), while hops leave each line one stroke and read the
  same everywhere. A hop needs both strokes straight where they cross and
  room for its arc: a line is stepped over from 12 px past its corner on
  (the hop's crown that far below a corner above it), and an edge whose
  end leg its shape's outline tilts a few px takes part like any other;
  a crossing in a corner's rounding, next to an arrowhead or a node, under
  another level line a few px above, where the arc would touch a label
  chip, a frame's border or its title or a curve passing by, right beside
  another crossing that takes no hop, or on an edge with its own `curve:`
  keeps the casing's gap (never within a head of an end, spread so no
  line reads as dashed, and never in a short jog it would take whole).
  Next to a hop the gap is cut into the line that does not hop there, so
  no line steps over one crossing and is cut at the next (where both hop,
  the crossing is drawn plain). A hop's feet keep a foot and a join's
  width clear of every crossing that takes no hop — one its own bridge
  gave up for standing in the leg's corner room, and one right beside a
  barred crossing, like any other — so no hop springs from a line it
  does not step over; on a long leg, whose stroke leaves its line
  sooner before a corner, the feet keep that much further from the
  corner and both arcs come out the quarter circles they are. A gap in a
  corner's rounding is cut into the line that runs straight there, not
  into the turning one, whose corner it would cut off its leg (two
  lines that cross each other twice, each in a corner of one, keep a
  gap at a corner). A drawing of more than 400 edges still draws its
  crossings plain. Over the six gated fixtures (static | routed) 363 | 416
  of the 405 | 465 crossings are hops; the most gaps cut into one line
  fell from 9 | 12 to 2 | 2, and bench-75's SVG from 66.6 to 60.4 kB
  (272 mask holes -> 27). Hops are paint: `Scene` keeps the
  plain paths, which is what a host draws from, `to_svg` strokes them, and
  picking follows the paint — `Scene::edge_at` and `hits_in_rect` cover a
  hop's arc, and at the crossing under a hop they answer the line that is
  stepped over, not the one stepping over it. The painter and a pick work
  the hops out by one rule from the same legs, read in one order, in
  `scene()`, `route()` and under a drag alike. An architecture or
  gitGraph scene, whose own painter strokes every edge plain, takes no
  hops and is picked plain.
- **A fan is drawn as a comb** (report B4). A new last path stage (`comb`)
  puts each box side's ends in one order: its teeth take the side's ports
  in the order of their turns, and the tracks of the teeth stepping one
  way are put in the same order — the tooth turning furthest out leaves
  from the outermost port on the track nearest the box — moving as few as
  that takes (a tooth out of order gets a track of its own between its
  new neighbours', or every track is fitted a pitch from the next as
  near where it lay as its tooth's room allows, or the tracks of each
  way are dealt out again among themselves). Where the tracks cannot
  follow the turns the ports follow the tracks instead: a hub whose
  leaves wrap onto two rows steps to the near row in the gap in front of
  it and to the far row in the gap beyond, so its teeth are dealt row by
  row — those to the near row from the outermost ports, each row nested
  in itself — and a hub beside a column of leaves, each tooth running
  straight into its leaf, takes its ports in the order of its tracks. A
  side is dealt again as it then stands until no deal undoes another
  crossing. The ports stage ordered a long edge down its channel
  and a reroute by the first point off their stubs and a Z by its chord,
  so a hub's fan came out with its tracks nested and its ports not:
  dense-td's hub `n16` (twelve edges out of one side, one in) crossed
  itself 14 times under its box in `scene()` and 8 times in `route()`,
  now 0 and 0. Where every end of a side is such a tooth, its ports are
  also spread one pitch apart between the outermost two (bench-75's
  `svc3`: 14 / 22 px -> 18 / 18). The edges stay separate strokes, each
  its own port and track: merged onto one trunk they could not be told
  apart, picked or styled one by one. A side is combed only where that
  leaves the drawing with fewer crossings (its ports spread only where it
  adds none) and nothing else worse by the yardstick's own clearances: no
  line through, along or newly cramped beside a box, no more frame
  borders, title chips or labels crossed, no two lines on top of each
  other or closer beside each other or along a frame's border for longer
  than before. Two stubs of the side itself are not held against it:
  they stand as far apart as its ports in any order, so a hub with more
  ends on a side than fit a spacing clear apart (ten on the bottom of a
  small box, 11 px between ports) is combed like any other, in `route()`
  too. A track that lies beyond its room may move back towards it, and a
  label some line crosses already — the label stage places it afresh —
  is no reason to refuse a comb; nor is a track that runs longer beside
  the line it already ran beside because its port moved along the side.
  What a comb cannot undo is a path that is no tooth: an edge the router
  led out one way and back under the fan, one that jogs sideways before
  its track (it is dealt by its first step alone), a tooth whose track
  runs straight into its far end across the teeth beyond it, and two
  edges whose far ends lie the other way round, where putting them in
  order would cost a crossing elsewhere (dense-td's `n16 -> n37` under
  `n20 -> n37`). The same rule runs in `scene()`, `route()` and
  `route_sized()`. In `route_partial()` an end a drag keeps stays where
  it is and the others comb round it, as far as the frame's time allows:
  a drag frame deals a side once, leaves a side with more than six teeth
  to deal as the stages before drew it, and combs nothing once it
  redraws 16 edges or more — a hub's worth, the frames that take 5 ms
  and more of the 6 a drag frame has. Such a fan stays on the axes like
  any other edge and is combed when the drag ends and the host calls
  `route()`. Over the six gated fixtures (static | routed): crossings
  inside fans 29 | 36 -> 9 | 13 (fanout-frames 0 | 1 -> 0 | 0, the two
  ends of its hub's bottom side no longer cross in `route()`; dense-lr's
  hub `n12` 2 -> 0 there), drawn crossings 428 | 494 -> 405 | 465,
  defects 47 | 46 -> 46 | 44. Over 120 generated hub fans (one hub, 5 to
  16 leaves, wrapped onto two rows or stacked in a column): drawn
  crossings 222 | 307 -> 103 | 136, no drawing with more; 3 | 2 drawings
  keep crossings inside the fan, 7 | 4 in all, each a path of the kinds
  above. Over 303 generated flowcharts drawn crossings 2 874 | 2 775 ->
  2 834 | 2 714 (defects 87 | 91 -> 84 | 90, no file with more defects,
  one with a crossing more), over 964 state diagrams 712 | 826 ->
  670 | 712 (defects 616 | 537 -> 615 | 536).
- **A hub keeps its order under a drag.** In `route_partial()`, a side
  that takes one redrawn end more than it has room for round its kept
  ends is spaced afresh in the order it is drawn in — the kept ends close
  up and none changes places — where it was re-sorted by where each edge
  first heads. Ends thrown more than 20 px by a 1 px drag of a node they
  do not touch: bench-75 16 -> 13 (dense-td 5, dense-lr 0 as before).
- Known costs: a comb's teeth run side by side a track pitch apart where
  they crossed each other, which the yardstick counts as cables (pairs of
  edges 6-26 px apart for over 100 px: 124 | 139 -> 132 | 141 over the six
  gated fixtures), and on a crowded side closer than the spacing clear,
  as its ports stand (pairs under 12 px apart for over 24 px: 31 | 33 ->
  30 | 37). Nested, the label of an inner tooth has a neighbour beside
  its whole step: in `route()` one more of dense-lr's fan labels sits
  over a neighbouring line (3 -> 4), and where three teeth nest a pitch
  apart a label chip wider than the pitch covers its neighbours. Judging
  each side's comb costs time in `route()`: 15 % on bench-75 (7.3 ->
  8.4 ms, the fastest of 15 calls, three runs each way), 4 % on dense-lr
  (3.65 -> 3.8 ms), 2 % on dense-td (5.7 -> 5.8 ms); `scene()` is within
  2 % either way on all three. Under a drag the stage works to a budget
  (above): over `quality::drag_frames`, the fastest of 42 timings of
  each `route_partial()` frame, the slowest frame takes 5.17 -> 5.17 ms
  on bench-75 (`gw` dragged across the drawing), 5.57 -> 5.54 ms on
  dense-td (`n16`) and 4.95 -> 4.97 ms on dense-lr (`n12`), no frame over
  6 ms; the mean frame 1.4 % longer on bench-75, unchanged on the other
  two. A pick on a line takes up to a
  quarter longer (bench-75 26 -> 33 us per `hit_test` along its edges,
  dense-lr 12 -> 14, fanout 4.5 -> 5.2), for working out the hops near
  the pointer; `to_svg` of bench-75 takes a fifth less time
  (4.1 -> 3.2 ms, fewer masks).

## [0.38.0] - 2026-11-10

### Highlights

Flowchart parity phase B: B10, edges on the axes. No public API is removed
or changed.

- **Flowchart and state edges are drawn on the axes, with rounded corners,**
  as mermaid 12.2's ELK renderer draws them, where they were S-shaped
  curves, bowed twins and splines. An edge between adjacent ranks is a Z
  (an L into a side) stepping across the gap, its label on the step, or
  on the straight run into the target where the gap has room for the step
  between the source and the label; a long edge runs down its layout
  column; the steps in one gap sit on their own tracks, ordered so their
  turns cross as little as possible. A straight edge stays straight; an
  edge with an explicit `curve:` / `linkStyle … interpolate`, note links
  and self-loops keep their curves, as do the edges of a drawing with more
  than 400 edges (past the router's cap; counted per part, each subgraph
  laid out on its own in its `direction` and the rest round them), but for an S whose ends lie
  under 28 px apart across, which is squared there too; back-edge lanes,
  on the axes already, are not redrawn, though a lane can now take the
  other side (bench-75's static `dash -> user` runs over the top through
  `edge` and `app`, as its `route()` lane already did; see Known costs
  under Changed); class and ER output is byte-identical.
- **Dragging keeps the look.** `route()` and `route_partial()` draw the
  same idiom; hosts get the path as `SceneEdge::waypoints` with rounded
  corners, and picking follows it.
- **Cleaner drawings.** Over the 14 corpus drawings (static | routed):
  S-shaped curves 92 | 112 -> 0 | 0, defects 57 | 90 -> 47 | 46, drawn
  crossings 499 | 504 -> 428 | 494; over 303 generated flowcharts defects
  404 | 331 -> 87 | 91. Known costs are listed under Changed (parallel
  cables on the corpus 97 | 107 -> 128 | 143 pairs, some LR fan labels
  over a neighbouring step, dense-td's `route()` crossings 73 -> 83); the
  small corpus drawings render in about their 0.37.0 time (0.5-1.2x,
  benchmark medians).
- **Benchmark re-measured on 0.38.0:** about 106x faster than mermaid
  12.2.0 (geometric mean over 25 diagrams), 19 of the 25 under a
  millisecond, SVG 1.5-25x smaller. The 0.37.0 run said 126x; the drop is
  the shared box, not this release: flowmaid's medians match that run's
  (1.01x overall, 0.90x over the 15 flowchart and state diagrams) while
  mermaid's ran 15% faster.

### Changed

- **Flowchart and state edges are drawn on the axes, with rounded corners**
  (report §2.1, B1, M2, M5, P0 #14), as mermaid 12.2's ELK renderer draws
  them, where they were S-shaped cubics, bowed twins and splines through a
  long edge's dummies. A new stage (`ortho`) runs after the ports are
  placed and before the router: an edge between adjacent ranks is a Z (an
  L into a side port) whose step runs across the gap, between its source
  and its label where the room above the label holds every step of that
  gap (the label then rides the straight run into the target, as mermaid
  draws a labelled branch), else with its label on the step; a long edge runs down its layout column, straightened within the
  room its dummies leave (21 px off a box, frame border, label or self-loop
  beside it, half way to the next column), stepping across a gap only
  where that room moves; a labelled twin bulges clear of its twin's line
  where the two would run together — unless the bulge would sweep across
  another end on its side or leave a composite holding both ends, when it
  is drawn plain and its label goes onto its own line, off its twin's; a
  straight edge stays a straight cubic. Each gap's steps sit on tracks a
  pitch apart (12.5 px, 6.5 px in a gap too shallow for that), ordered as
  libavoid orders a channel so their turns do not cross (a labelled fan's
  steps go under their labels when the room above them cannot hold that
  order at the least pitch, rather than two sharing a track); the steps of a
  fan going either way from a node fork apart on their own tracks, a step
  that carries its label keeps the label's half and its gap off the
  tracks beside it, and a step whose legs would cross a curve the stage
  leaves (a note card's link) or another step moves to the nearest place
  in its room that crosses fewest. In the static scene, two ends of one
  side whose paths still cross each other twice swap places (an L round
  the outside of a Z off the same side), and an end lying between a note
  card's link and its card goes to the link's other side, each kept only
  when the edges it changes cross fewer lines. A breadth side whose starts
  would run along their own row through a box (a `<<choice>>` fan spilled
  round the diamond's corners, past the note cards beside it) leaves on
  stubs planned nested by their order along the flow and steps in the gap
  instead (the channel nudge may still order two such steps by where their
  far ends turn when one of them is rerouted: bench-75's `svc1 --> queue`
  and `svc1 --> db` cross once either way, and the nudge puts that
  crossing under `svc1`). A long run in `route()` steps in the gap whose legs cross the
  fewest lines. The layout grows a gap by the
  tracks its steps need, in a drawing, or a part laid out on its own,
  of at most 400 edges (two at the plain gap, one more per further step one way).
  A state composite's edge to one of its own states leaves the
  composite's border from inside, straight into the state. `route()` and
  the drag path (`route_partial`) draw the same idiom; an end a drag holds
  on a hub starts where the base had it even across sides, so the redrawn
  step matches the kept ones, and a single cubic that a later spacing
  slid a few px off its line (a choice's two ends spread, a drag frame
  respacing a kept end) is squared again — straight under a px, else a Z.
  In `scene()` and `route()`, a corner whose rounding point a moved end
  slid away from or dropped (the spline swept such a corner over up to
  1 600 px: bench-75's `svc6 --> ext`) gets it back, 14 px from the
  corner; `route_partial` does the same for the edges it redraws, not for
  an edge it keeps whose end the ports stage respaces (see Known costs). Past the router's
  400-edge cap (counted per part a `direction` lays out on its own),
  where the router and its nudge leave a drawing as built,
  the builders' curves stay too and no gap grows for tracks (a 531-edge
  chart's `route()` 25.7 -> 2.6 ms), but for an S under 28 px across,
  which the last stage squares whatever the size.
  The path comes as `SceneEdge::waypoints` (each corner flanked by points
  14 px either side, or half the shorter adjoining leg where a leg is
  under 28 px, which the painter's spline turns through as a curve of
  about 8 px radius, tighter at such a corner), `bezier` only a fallback
  whose controls only roughly follow the path (its controls where the
  axis stage put the first and last corners, or a straight line for an
  edge the router, its nudge or its spacing pass redrew; its ends on the
  end nodes' outlines, usually but not always at the path's ends, so a
  host reads the drawn ends from `waypoints[0]` and `waypoints.last()`),
  so pick == render as before. Explicit
  `curve:` / `linkStyle … interpolate`, state note card links,
  self-loops, invisible `~~~` links and class / ER scenes are unchanged
  (class and ER output is byte-identical). Back-edge lanes are not
  redrawn, but `route()` now counts each border of a frame holding
  neither end that a lane's legs would cross when it picks the lane's
  side, and a lane can land on the other side from 0.37.0 (bench-75's
  static `dash -> user` now runs over the top, as its `route()` lane
  did). The router weighs a lateral run as `route()` does in
  the static scene too (`H_WEIGHT` 1.0), prices a forward edge's run
  along a node's flank, takes a second pass over pairs still drawn on top
  of each other, searches a way round for a static unlabelled edge
  crossing four or more others — and, in both modes, for an edge crossing
  a note card's link out of a node it shares (in the static scene also one
  crossing an edge out of a node it shares twice) — and the static reorder (G9) compares two
  squared paths off one side over their whole corners, so a fan's Ls
  turning the same way nest. The ports stage steers a Z or an L by the
  chord through its corners and slides an end's leg along with it (an end
  moved round a diamond's corner no longer kinks back to its old line),
  settles a side whose ends all hold finished square paths (a second pass
  leaves a 24-end hub as drawn), and puts an end heading into its own
  frame at the end of the side it lies at; the label stage keeps a long
  edge's label in its dummy's slot when the edge runs straight, restacks a
  compact branch point's fan whose labels crowd each other, and a
  nearly-on label lands on its new line. Two-point straight paths are
  drawn as straight cubics; an end sunk into a drum's lid along an axis is
  brought back to its outline. A path's rounded corners are sampled with
  a few chords (its legs as lines) for hit-testing and the label stage,
  which keeps the static scene near its 0.37.0 time on the corpus.
  Measured against 0.37.0 (c72e56b, the code B10 was built on), over the
  14 corpus drawings (static | routed):
  defects 57 | 90 -> 47 | 46, S-cubics 92 | 112 -> 0 | 0, splines 23 | 24
  -> 0 | 0, bows 2 | 2 -> 0 | 0, end kinks 74 | 94 -> 1 | 1, edges on a
  frame border 11 | 20 -> 0 | 7, drawn crossings 499 | 504 -> 428 | 494
  (bench-75 349 | 375 -> 302 | 361, fanout-frames 3 | 3 -> 0 | 1,
  dense-td 92 | 73 -> 80 | 83); bench-75 defects 5 | 27 -> 4 | 1. Over 964
  generated state diagrams: drawn crossings 762 | 1 021 -> 712 | 826,
  defects 633 | 558 -> 616 | 537, pairs of edges out of one node crossing
  each other twice 20 | 17 -> 14 | 16, edges through a node 45 | 55 -> 32
  | 39; over 303 generated flowcharts: crossings 2 902 | 2 988 -> 2 874 |
  2 775, defects 404 | 331 -> 87 | 91. Known costs: parallel cables (a
  channel's tracks, a fan's bundled stubs) 97 | 107 -> 128 | 143 pairs
  on the corpus; bench-75's static crossings still above mermaid's 222
  (its layout's node order bounds them); two more edge-frame pairs there
  (2 -> 4: `dash -> user`'s lane now runs over the top, through `edge`
  and `app`); dense-lr's LR fan
  labels over a neighbouring step (static label-over-line 1 -> 5);
  dense-td's `route()` crossings 73 -> 83; plain twins' labels over a line
  in narrow composites; and on bench-75 `route()` takes `job1 -> svc1`'s
  lane round the other side from the static layout (its planner reads gap
  depths in px); a 1 px drag throws one more unrelated end on dense-td
  and on bench-75 (the re-rounded corners change where the ports stage
  reads a kept path heading); in a `route_partial` frame an edge the drag
  keeps whose end the ports stage respaces keeps its old corner points,
  so its painted curve can sweep its corner by up to about 14 px. Static
  `scene()` takes about its 0.37.0 time on the small corpus drawings
  (renders 0.5-1.2x, benchmark medians); against the phase-B baseline
  (5f318a0, before 0.33.0) it is up to 1.9x (fastest of interleaved
  runs: 1.3-1.9x on eight of the eleven, advanced the slowest, its
  labels, ports and nudge over 18 squared paths; lr and fanout take
  less), mostly from the layout and edge work released in 0.34.0-0.37.0.
  Drags take less than before on the large
  ones: a full `route()` drag frame on bench-75 averages 8.7 ms (13.1 ms
  at the phase-B baseline), and `route_partial` 3.2 ms.

### Fixed

- A double-quoted `|…|` edge label may now hold a `|` (#106, #105,
  contributed by arifintahu): `A -->|"a | b"| B` used to fail with
  `unknown edge operator`, while `A -- "a | b" --> B` and a quoted node
  label already worked. The label ends at the closing quote when a `|`
  follows it; unquoted labels still end at the first `|`.

## [0.37.0] - 2026-11-09

### Highlights

Flowchart parity phase B: B9, compound layout. No public API is removed
or changed.

- **`direction` inside a subgraph or a state composite now works, as in
  mermaid.** A block whose members link to each other, and which no edge
  joins to a node outside it (in either direction), is laid out on its
  own, in its own direction, and placed in the drawing like one node the
  size of its frame (nested blocks too); edges to or from the block
  itself are fine. Once an edge crosses its border to or from a member,
  the block takes the direction round it, which is mermaid's rule. The state
  showcase's `Validating` composite (`direction LR` in a top-down diagram)
  is now one row, 413 × 92, where it used to be a 126 × 368 column; the
  canvas is 535 × 873 (mermaid: 459 × 109 in 649 × 886).
- **Dragging and picking keep up.** `route()` and `route_partial()` route
  each block in its own direction. Dragging a state inside a composite
  grows the frame, and a drag outside a block leaves it alone: 0.5 ms a
  frame on average on `examples/state.mmd` (2.0 ms before). Picking still
  follows the drawn strokes.
- **No flowchart in the corpus changes:** its subgraph `direction`s are all
  linked across, or set on members with no links among them. Over a
  separate 1 351-input set of flowchart and state sources with a
  `direction` line, 277 change: crossings 1 110 -> 932, edges
  through frames 78 -> 54, defects 376 -> 316 (but edges drawn on top of
  each other 76 -> 106, mostly in hub fans to blocks).
- **A tidier README:** a table of contents, one section per diagram type in
  the same shape, and the overview brought up to date.

### Fixed

- **`direction` inside a subgraph or a state composite is honoured**
  (report B3, P0 #10). It used to be read only to keep a subgraph's
  edge-less members on one row: the showcase's `Validating` composite
  (`direction LR` in a top-down state diagram) was a 126 × 368 column on a
  403 × 1 133 canvas, where mermaid draws one row. A subgraph whose own
  `direction` differs from the one round it is now laid out on its own, in
  that direction, as one block placed in the drawing like a node the size
  of its frame (recursively: mermaid's documentation example of `TB`, `RL`
  and `BT` blocks nested in an `LR` chart draws as mermaid draws it). The
  rule is mermaid's, for flowcharts and state diagrams alike: the
  direction holds while no edge joins one of the subgraph's nodes to a
  node outside it, in either direction — edges to or from the subgraph
  itself are fine, and meet its
  frame as they meet any node's border, labelled and ported as usual —
  and the subgraph takes the direction round it once an edge crosses its
  border to or from a member, a member links to its own subgraph, or an
  edge reaches a subgraph nested in it. Members with no links among them
  keep the line they already had across the flow round them. `Validating` is now a 413 × 92 row and the canvas 535 ×
  873 (mermaid: 459 × 109 in 649 × 886); a fork or join bar in such a
  block lies across the block's own flow. `route()` and `route_partial()`
  route each block in its own direction too, then the drawing round it
  with the block's frame as it now stands: dragging a state inside a
  composite grows the frame and redraws the edges to the frame, and a drag
  outside a block leaves the block's drawing alone (`route_partial()` on
  `examples/state.mmd`: 0.5 ms a drag frame on average, 1.6 ms at worst;
  2.0 ms before). The scene contract is unchanged:
  nodes index-parallel with the graph, its edges first, then its
  sub-edges in order, frames outermost-first at their nesting depth, and
  picking follows the drawn strokes. The quality harness reads an edge
  inside such a block along the block's direction (`wiggles`,
  `frame_side`, `lat_wiggles`). No corpus flowchart changes: every
  subgraph `direction` in the flowchart corpus and quality fixtures is
  either linked out of (`advanced`, `subgraph`, the dense fixtures) or set
  on members with no links among them (`fanout-frames`); among the
  test-suite sources only the first composite-note source changes (its
  `Outer` composite, `direction TB` in an LR diagram, is now laid out
  top-down; two of its note links run straight, so the elbow count floor
  in `note_links_match_between_scene_and_route` is 61, was 63). Over a
  1 351-input set of flowchart and state sources with a `direction` line,
  277 change: crossings 1 110 -> 932 (`route()` 1 198 -> 1 100), edges
  through frames 78 -> 54, defects 376 -> 316 (`route()` 396 -> 366;
  edges running on top of each other 76 -> 106 of them, mostly in hub
  fans to blocks), and the canvas grows a median 22 % (a row where there
  was a column).

### Documentation

- **README reorganised.** A table of contents and a diagram-type table
  (header, example file, whether it can be dragged) up front; one section
  per diagram type in the same shape (example, then a "Supported subset"
  list), with new sections for user journeys, git graphs and architecture
  diagrams, which had only a roadmap line; the flowchart syntax split
  into subsections (shapes, metadata, labels, edges, edge ids, subgraphs,
  styling, links, accessibility) instead of paragraphs of up to 4 900
  characters; the interactive API gathered in one place; and the roadmap
  reduced to a checklist (`$$math$$` was listed three times).
- **README corrections.** The pipeline overview names what the layout
  does today (cycle breakers from the walk that reverses fewer edges,
  subgraph seating, narrowing, compound blocks, the edge-finishing
  stages) and no longer says hosts must hit-test themselves or that long
  edges bow sideways. The swimlane text-DSL example now renders: it had a
  trailing `#` comment, and comments are whole lines only. The
  sub-element example is now complete.
- **README claims checked against the code.** An independent review of
  every claim corrected overclaims that had built up:
  - not every mermaid 12.2 header gets the "not supported yet" error
    (some newer ones, such as `ishikawa` or the short form `xychart`, are
    read as flowchart text, and `-beta` previews such as `venn-beta` or
    `railroad-beta` give a generic parse error);
  - sequence diagrams have eight arrows, not all of mermaid's;
  - per-item `<title>`s exist in flowchart, state, journey and sankey
    diagrams only;
  - the 3:1 / 4.5:1 contrast holds for the mermaid themes, with two
    named exceptions; those themes, not the default `flowmaid` one,
    re-ink text on a `style` or `classDef` fill their ink would not read
    on;
  - an unknown theme name falls back to `flowmaid`;
  - flowchart edge labels draw `<br/>` as a space;
  - timeline labels keep entity codes as written;
  - sankey's default `justify` puts every sink in the last column;
  - the text DSL takes no `auto` port, and JSON edge styles read `color`,
    not `stroke`;
  - git lanes repeat colours past eight;
  - `bench-75` has 21 nodes and 75 edges, not 75 nodes;
  - the `--compact` example now folds;
  - the `gitGraph` and `architecture-beta` version tags are corrected
    (0.21.0 and 0.23.0);
  - mermaid.js 12.2.0 is about 5.5 MB minified (1.6 MB gzipped), not
    2.5 MB, and the 200 px wrapping default is mermaid 11's (12.2 wraps
    at 120);
  - `advanced.mmd` covers most shapes and link types, not all;
  - in the swimlane text DSL, `<br/>` in edge labels and lane titles is
    kept in the parsed diagram and `AdvanceScene` but drawn on one line
    in the SVG;
  - a `Scene` edge is its `bezier` only when its `waypoints` are empty
    and it sets no mermaid `curve`; long edges, back-edge lanes and
    rerouted edges are drawn through their `waypoints`;
  - the second cycle-breaking walk runs only on graphs of up to 400 nodes
    plus edges, and narrowing runs once the drawing is placed and is
    skipped above 600;
  - an edge from outside into a member also makes a block take the
    direction round it, not only a member linking out;
  - a sankey with a cycle (which mermaid rejects) is drawn, its closing
    links running back leftwards;
  - a block whose members have no links among them ignores its own
    `direction`: its members lie side by side across the flow round it,
    where mermaid lays the block out in its own direction (a
    `direction LR` block in a `TB` chart is a row in flowmaid and a
    column in mermaid).
- **Benchmark re-measured on 0.37.0:** about 126× faster than mermaid
  12.2.0 (geometric mean over 25 diagrams; the 0.34.0 table said 105×),
  SVG 1.5–23× smaller.

## [0.36.0] - 2026-11-09

### Highlights

Flowchart parity phase B: the B8 follow-up (layering) and the
non-flowchart leftovers from phase A. No public API is removed or changed;
two small additions.

- **Subgraphs fed by a hub sit below it, whole.** A member that only links
  onward, or the members of a subgraph that narrowing stacked, no longer
  stay on the hub's row and drag the frame across its edges. Over a 5 337-
  input set the 96 flowchart and state diagrams that change lose most of
  their defects (168 -> 35), edges through frames (89 -> 16) and crossings
  (364 -> 243). No corpus diagram changes.
- **Large random graphs draw as in 0.34.0 again.** 0.35.0 packed them so
  tight that `route()` ran edges through nodes; graphs of more than 400
  nodes and edges keep their cycle breakers in source order.
- **Journey and timeline text wraps balanced** — no last word left alone —
  and a timeline's `<b>` / `<i>` survive a line break.
- **gitGraph merges look like merges** (the elbow goes by link kind, as in
  mermaid), and `order: 0` ties as mermaid's do.
- **ER labels stay off neighbouring lines.**
- **Pies past sixteen slices and journeys past ten actors** give repeated
  colours a second cue (hatching, dot shapes); smaller ones draw exactly as
  before. New: `pie::slice_hatch`, `journey::actor_mark` / `ActorMark`.

### Added

- `pie::slice_hatch(i)` (with `pie::HATCH_W`, `HATCH_PITCH`,
  `HATCH_OPACITY`): the hatching a host draws over slice `i` past the
  sixteenth, so a painter of `PieScene` matches the SVG.
  `journey::actor_mark(i)` and `journey::ActorMark`
  (`Circle`/`Square`/`Diamond`/`Triangle`, `#[non_exhaustive]`): the
  shape of actor `i`'s dots, for painters of `JourneyScene`.

### Changed

- **A subgraph fed from outside every subgraph starts below its feeder**
  (report §2.9, B8b P1). 0.35.0 started a subgraph's edge-less members on
  its first row, but read that row off the members that link out of the
  subgraph: a member that only links onward (a source) still sat on the
  drawing's first layer, level with the hub, and dragged the frame up across
  the hub's row and its edges (a generated hub-and-subgraphs drawing went
  from no defects to 7, four of its edges through a frame, and 1 938 to
  3 387 px wide). And once narrowing stacked or folded a subgraph, the
  ranking-only links it adds joined every member to the hub, so the
  edge-less members went back to the first layer too. Now a subgraph's
  first row is the row just below the topmost node outside every subgraph
  that links into it, and every member nothing links into starts there:
  edge-less members, chains of their own, members linking onward (to a
  plain node or into another subgraph), and members leading to one the hub
  feeds, which then sits a row lower. A node outside the subgraph that only
  such members link into moves down with them (`nightly job --> mail
  relay`), and a subgraph they link into follows a row further down, whole,
  even along a chain of subgraphs (hub → Alpha, Alpha → Beta, Beta →
  Gamma: one zone per row, as mermaid draws it). Narrowing's stackings rank
  a subgraph below its sibling but no longer decide where it starts, and
  leaf staggering no longer lifts a member above its subgraph's first row.
  Left alone, so the drawing keeps its 0.35.0 layering there: a subgraph fed
  only from other subgraphs (the dense corpus fixtures: seating there
  re-laid them, 27 % more drawn crossings and `route()` 40 % slower), a
  member a cycle breaker reaches from outside, and a subgraph whose seating
  would move a node outside it that another node also links into (moving
  it would stretch that node's line: dense-lr would move 25 of its 52
  nodes a row). No corpus or fixture drawing changes. Over a 5 337-input
  set, the 96 ordinary flowchart and state diagrams that change (three
  large random graphs aside) lose most of their defects (static 168 -> 35,
  0.34.0 had 275; `route()` 166 -> 52), edges through frames (89 -> 16;
  `route()` 87 -> 17), lines under title chips (48 -> 31) and crossings
  (364 -> 243). Nine of them gain one or two edges through a frame against
  0.35.0: eight where the ordering puts a subgraph between two nodes linked
  to each other — a line from a node in one subgraph to another subgraph
  placed beyond a third, or two linked plain nodes on either side of a
  frame that spans their rows — and one (a TB load balancer feeding four
  tiers) where a dotted line clips the corner of a one-column subgraph whose
  title fills its top. Two of the nine (a cyclic stress input with dotted
  links, and a two-hub diagram of zones) are also worse than in 0.34.0,
  with two edges through a frame where it had none.
- **Large random graphs keep their cycle breakers in source order** (B8b
  P2). 0.35.0 took them from whichever of two depth-first walks reversed
  fewer edges; on a 518-element random graph that shallower layering read
  as a ribbon and was packed tight (10 368 -> 3 726 px, `route()` edges
  through nodes 24 -> 71). Graphs of more than 400 nodes and edges now
  keep the walk in source order and draw as in 0.34.0; smaller ones, where
  the second walk keeps a drawing off the order its lines are written in,
  keep the choice. A narrowing step that adds edges through nodes now must
  save two crossings per such edge. The 1 000-node synthetic benchmark
  therefore draws as in 0.34.0 again (a 7.9 MB SVG instead of 6.8 MB), and its
  layout takes about as long as 0.34.0's: roughly twice 0.35.0's on a shared
  4-vCPU box (1.9–2.5 s against 1.0 s), the full render 2.8–3.3 s against
  2.5 s.

### Fixed

- **Journey and timeline text wraps balanced, and keeps its styling.**
  Long journey task names and timeline periods and events were cut
  greedily, so a last word could be left alone on its line ("… report
  for the | team"); they now wrap like node labels — as few lines as
  before, evened out, a word wider than the column kept whole. A
  timeline's `<b>` / `<i>` run that a break cuts used to lose its style
  on the later lines (each drawn line is read on its own); every line it
  reaches now opens it again. Journeys print tags verbatim (as mermaid
  does) and now measure them as the characters they are, so a name
  with tags keeps within its wrap width and its column. Text that fits
  is drawn as before.
- **A gitGraph merge into a farther lane is drawn as a merge.** The elbow
  between two lanes ran along whichever lane was farther from main, so
  `checkout feat` then `merge main` came out as a fork out of main's
  commit, in feat's colour, and a fork into a nearer lane (a branch
  given a lower `order:` than its parent) as a merge. Like mermaid, a
  fork now leaves its parent across the lanes and runs along the new
  branch, and a merge runs along the merged branch, in its colour, and
  climbs into the merge commit, whichever lane is farther out. (A commit
  sitting on the run's stretch still moves it to the other lane.)
- **`branch x order: 0` ties the way mermaid's does.** Mermaid reads a
  branch without `order:` as `order: 0` and keeps creation order among
  ties, so an explicit `order: 0` branch sits among the unordered ones
  in the order they were created; flowmaid put every `order: 0` branch
  before all unordered ones. Main still comes first, and `order: 1` and
  up still follow.
- **An ER label no longer sits on a neighbouring relationship's line.**
  Where two relationships run close (a pair between the same entities, a
  cycle), a label pill could cover the other line, which then read as
  passing under the wrong label ("employs" over "works in"). A pill that
  covers another line now moves along its own line, or beside it, to a
  spot clear of every other line and every crow's foot — only when that
  spot covers no more pills or tables than where it was (a pill over a
  pill hides more than one over a line), so in the tightest layouts it
  can still stay. A pill clear of the other lines stays where it was;
  the corpus, example and fixture diagrams are unchanged. (The crossing
  "X" a pair of relationships drew under `direction LR` was already gone
  with 0.34.0's pair-aware ports; a test now holds it for LR, RL, TB and
  BT.)
- **Pies with more than sixteen slices tell every slice apart.** The
  sixteen slice colours start over at the seventeenth slice, which then
  took the first one's colour — and on a full pie sits right beside it —
  with the same legend swatch. Each later turn of the colours is now
  hatched over its fill, wedge and swatch alike (stripes in the canvas
  colour at 45° for slices 17–32, then 135°, 0° and 90°), and a label
  inside a hatched wedge keeps a halo in its slice colour. Pies of up to
  sixteen slices draw exactly as before.
- **Journeys with more than ten actors tell every actor apart.** The ten
  actor colours start over at the eleventh actor, whose dots then
  matched the first one's in the legend and on every task. Each later
  turn of the colours now draws its dots as another shape — squares for
  actors 11–20, diamonds for 21–30, triangles for 31–40. Journeys of up
  to ten actors draw exactly as before.

### Documentation

- 0.35.0's note on narrowing mentioned it only in passing: class diagrams
  share the flowchart layout, and the 2.5 : 1 entry to narrowing re-laid
  34 of 1 583 generated class diagrams (most equal or better; a dense
  stress diagram came out 23 % smaller but with one long diagonal line
  across its bundle). This release changes no class diagram.

## [0.35.0] - 2026-11-04

### Highlights

Flowchart parity phase B, package B8 (layering), on top of 0.34.0. Drawings
change where layering matters: subgraphs fed by a hub, broad flowcharts, and
diagrams whose lines are written in a different order. Of the corpus
diagrams only `fanout-frames` changes. No public API changes.

- **Subgraphs fed by a hub read cleanly.** A subgraph's edge-less members
  start on its first row instead of beside the node that feeds it, so the
  hub's edges no longer cut through the frame (over 600 generated drawings,
  edges through frames fall 71 % and defects 64 %).
- **Narrowing never makes a drawing worse.** A broad flowchart (from 2.5 : 1)
  is narrowed only by steps that keep its area and edge length in check, and
  a hub feeding a column of subgraphs keeps them in one column, as mermaid
  draws it.
- **Stable when lines move.** Moving a declaration line or shuffling the edge
  lines barely moves the drawing (the dense TD fixture stays within 5.7 % of
  its width, where it used to swing by a third either way).
- **Faster interactive routing.** `route()` skips the segments that miss
  every obstacle before clipping them: the routes are byte-identical, with
  6–9 % fewer instructions on dense diagrams.

### Changed

- **A subgraph's edge-less members sit in its first row** (report §2.9,
  B8 review r1). A member with no edges (or a chain only the subgraph's
  own members join) used to land on the drawing's first layer, beside
  whatever feeds the drawing: a hub that reaches a subgraph through one
  of its members sat level with that subgraph's other members, and its
  edges to the next layer struck through the frame. Such a member now
  starts on the subgraph's first row — the top layer of its members that
  link out of it — as mermaid draws it; inside a nested subgraph it keeps
  its place when its outermost subgraph already starts on that row. A
  subgraph nothing links out of keeps its place. Over 600 generated
  hub-and-subgraphs drawings, edges cutting through frames fall 71 % and
  defects 64 %; the corpus and fixture drawings are unchanged.
- **Narrowing a broad flowchart never grows it** (report M11). A drawing
  broader than 2.5 : 1 (it was 4 : 1; class diagrams ride the same
  layout) is narrowed by stacking a subgraph below its sibling, folding
  three or more siblings that share a layer into two runs, pulling
  sources down beside their targets, or staggering leaves into two rows
  — but every step is now kept only when it adds at
  most 2 % to the drawing's area and 10 % to its total edge length, and a
  stacking or fold at most 15 % to the edge length along the flow (the
  detour past the sibling). Leaf staggering and source pulling are held
  to the area and length limits too, so some leaf fans now stay one row
  where a staggered second row would have grown them (a random leaf
  fan keeps 2 052 x 276 px where it was staggered to 1 283 x 459, its
  crossings 14 -> 8; over 120 random fans defects and crossings fall
  slightly). A step may cut more edges across boxes than before only
  where it saves more crossings than that. A hub feeding six frames of
  different heights (`fanout-frames`) keeps them in one column, as
  mermaid draws it (its third frame used to step into a second column,
  9.7 % more area). A fold rarely passes: its later run's edges thread
  past the earlier run's frames, which the flow limit refuses for frames
  deep along the flow (3 of some 1 800 generated and corpus flowcharts
  fold); it wins for a TB row of shallow frames and leaves under one hub,
  a 4.9 : 1 ribbon folded into two rows.
- **Moving a node's declaration line barely moves the drawing** (report
  §2.9, P1). Moving `n45`'s line in the dense TD fixture to any other
  top-level line used to swing its width 4 155 – 5 740 px, a third either
  way of the old 4 : 1 entry to narrowing and of a stacking refused for
  its node hits; it now stays within 4 249 – 4 492 px (+5.7 %). The
  cycle breakers no longer follow the order the edge lines happen to be
  written in alone: of a walk in source order and one in the order the
  targets were declared, the one reversing fewer edges wins (source
  order on a tie). Shuffling bench-75's edge lines used to lay it out
  1 772 – 2 129 px along the flow with 56 – 68 of its 75 edges pointing
  along it; now 1 772 – 1 906 px with 66 – 68. No corpus drawing
  changes; the 13 of some 1 800 generated flowcharts that do lose most
  of their defects, and 15 of 964 generated state diagrams change (the
  nested composites of the `nested-composite` note fixture now read
  left to right, in the order their transitions run).

### Fixed

- **`route()` scores candidate paths faster** (drag speed): a path
  segment whose bounding box misses a node, frame, title chip or label is
  skipped before the clipping arithmetic. The routes are byte-identical;
  a full `route()` of the dense fixtures runs 6-9 % fewer instructions
  (dense-td, dense-lr), bench-75 2 %.

## [0.34.0] - 2026-11-04

### Highlights

A large visual release for flowcharts, plus reworked class and state
diagrams, keeping flowmaid's interactive scene API and portable SVG.
Nothing public is removed or renamed and every function keeps its
signature, but a few structs gain fields (see **Breaking** under Changed),
so this is a minor bump. The detailed notes follow the highlights.

- **Arrowheads.** One 11 px head for every flowchart edge, thick `==>`
  included. The tip sits exactly on the node border, square to the side,
  and very wide `linkStyle` strokes grow their head.
- **Back-edges run in orthogonal lanes** beside the drawing, as in
  mermaid, and the same in `scene()` and while dragging. 2-cycles,
  self-loops (several labelled loops too) and edges inside their own
  subgraph are handled.
- **Subgraphs and canvas.** Nested subgraphs keep their nodes, frames are
  tinted by depth with borders of at least 3:1, the canvas fits the
  drawing with even margins, and nothing drawn is cut off.
- **Labels and ports.** A labelled gap leaves room for the label and both
  heads. A lone end is centred on its side, a fan spreads as an even comb,
  sibling labels keep 20 px apart, and there is no dead strip under a
  subgraph's first row.
- **Shapes.** Edge ends touch every shape's real outline (hexagon,
  cylinder, parallelogram, circle and the rest). Cylinders read as drums.
  Long node labels wrap (200 px by default, `wrappingWidth`), and diamonds
  stay no flatter than 1.6:1.
- **Themes.** mermaid's `default`, `neutral`, `dark` and `forest` are
  options through `%%{init}%%`, frontmatter, `SvgOptions::theme` or
  `--theme`. The semantic palette stays the default, byte for byte.
- **Styling.** `classDef default` styles every node, dotted edges are drawn
  as dots, and a `%%{ … }%%` directive written over several lines parses.
- **Class diagrams.** Notes, stereotypes, generics, `direction`, static and
  abstract members, two-way relations and lollipop interfaces; top-down
  hierarchies with orthogonal, rounded edges.
- **State diagrams.** Notes, a compact `<<choice>>` diamond, and fork/join
  bars that span their branches.
- **Interactive API kept, and faster.** Picking follows the painted stroke
  and `hit_test` is about 4.5× faster. A 1 px drag leaves unrelated fans
  alone, and routing stays finite for any node size. `scene`, `route`,
  `route_partial`, `hit_test` and `to_mermaid` keep their signatures.
- **Deeply nested JSON is an error, not a crash.** Advance JSON nested
  deeper than 128 levels returns an error instead of overflowing the
  stack (#77, #78).
- **Quality and tooling.** New defect metrics in the quality harness with
  ratchets, and a per-file benchmark (`bench -- files`).

### Added

- **Class notes are drawn.** `note "text"` and `note for Class "text"` draw
  as yellow cards (`style::NOTE_STYLE`); before, they were silently dropped.
  An attached note is linked to its class by a dotted line. `\n` and
  `<br/>` break lines, as in mermaid's docs (mermaid 12 itself prints `\n`
  as text). Each card is a scene node after the classes, so hosts pick and
  drag it like a box (`ClassScene::notes[k]` describes
  `scene.nodes[boxes.len() + k]`). Each connector is a `DottedOpen` scene
  edge after the relationships (`NoteBox::edge`). `class::route` accepts
  class centres alone, which puts each note 40px before its class, or class
  + note centres, which keeps notes where you put them. New:
  `model::ClassNote` (built with `ClassNote::new(text, class)`, as the
  parser builds it), `ClassDiagram::notes`, `class::NoteBox`. A diagram of
  notes alone draws them (the CLI used to stop with "no classes defined"),
  and `note for` a class the diagram never declares leaves the note free
  instead of creating the class — both as in mermaid.
- **Class stereotypes.** `<<interface>>` (or any `<<x>>`) inside a class
  block, or on its own as `<<interface>> Name`, draws as `«interface»` above
  the class name. The standalone form used to be a parse error, and the
  block form was skipped. New: `Class::annotations`,
  `ClassBox::annotations`, `ClassBox::header_h()`, `class::ANNOTATION_H`.
- **`direction TB|BT|LR|RL` in class diagrams** is honoured (it used to be
  ignored, and the layout was always top-down). An unknown direction is
  still ignored, as in mermaid. New: `ClassDiagram::direction`.
- **Generic classes.** `class Box~T~` is one class `Box` shown as `Box<T>`,
  so a later `Box : +size() int` adds to it instead of making a second box.
  Relation operands may carry the generic too. Member generics read
  `List<int>` by mermaid's own pairing rule. New: `Class::generic`,
  `Class::display_name()`.
- **Static and abstract class members.** A `$` or `*` classifier (after a
  method's `)` or at the end of the member) underlines or italicises the
  row instead of printing the character. New: `ClassRow::is_static` and
  `ClassRow::is_abstract`.
- **Class host helpers that match the SVG:** `class::rel_head(cs, j)`
  returns relationship `j`'s end glyph as drawn, and `class::card_spots(cs)`
  returns where each cardinality sits. Also new: `class::compartment_h`,
  `class::COMP_PAD`, `ClassRel::new` and `ClassRel::source_order`.
- **State diagram notes are drawn.** `note right of X : text`,
  `note left of X : text` and the `note … end note` block form used to be
  parsed and thrown away, so the output was identical with or without them.
  Each note is now a yellow card (`style::NOTE_STYLE`) joined to its state by
  a dotted line, placed the way mermaid places it: `right of` one layer
  after the state along the flow, `left of` one layer before it. A note sits
  in its state's composite, and a note on a composite links to the
  composite's frame. Cards are ordinary nodes, so `scene`, `route`,
  `route_partial`, `hit_test` and dragging work on them. Edge tooltips call
  them "note". A card that lands wholly to one side of its state across the
  flow (in `LR`, a `note right of` card below the next state) is linked from
  the state's side facing it, so the dotted line stays out of the channel
  the state's own transitions and their labels use. When that elbow would
  cross another line from the state (a transition to a state beyond the
  card, or a second note's link), the card keeps the ordinary link instead.
  In a diagram where a transition ends on a composite's frame, the static
  scene and `route` can still choose differently for a card, so its link
  can change shape at the first drag.
- **Two-way class relations and lollipop interfaces**, which were parse
  errors. A glyph on both ends of a relation draws one at each end
  (`Animal <|--|> Zebra`, `A *--* B`, `A o--o B`, `A <--> B`, `A <..> B`,
  `A <|..|> B`, mixed ends such as `A *--> B`); `bar ()-- foo` and
  `foo --() bar` draw the interface `bar` as its name alone, with a small
  circle where its line meets it. As in mermaid 12.2.0, each lollipop line
  makes its own interface (separate from a class of the same name), a
  lollipop facing another glyph (`A ()--* B`) joins two classes, and both
  kinds rank in source order, the left operand first. Any end glyph also
  goes on a dotted line now (`A *.. B`, `A ..o B` were parse errors).
  Cardinalities, labels, `route` and dragging work as on any relation. New:
  `ClassRel::from_kind` and `RelStyle::from_kind` (the `from` end's glyph),
  `RelKind::Lollipop`, `Class::lollipop` with `ClassDiagram::add_lollipop`,
  `ClassBox::lollipop`, `Head::circle` and `class::rel_tail(cs, j)` (the
  `from` glyph as drawn, like `rel_head`).
- **`layout::CHOICE_SIZE`** (28px), the side of an unlabelled diamond,
  public like `BASE_H` / `MIN_W` so embedders can reproduce node sizes.
- **Per-file benchmark.** `cargo run --release --example bench -- files
  [--runs N] <paths...>` times `render_svg` (parse + layout + SVG) on real
  `.mmd` files and prints TSV: name, diagram type, median and min ms of `N`
  runs (default 30, after 3 warm-ups) and SVG bytes, sorted by path.
- **The quality yardstick sees the defects it used to miss.** New
  `quality::Metrics::tail_fields`, printed by `examples/quality.rs` after
  the timing columns (every earlier column keeps its number and value):
  `end_tilt` / `end_tilt_max` (end glyphs whose drawn heading is more than
  10° off square to the side they land on, the radius on round nodes),
  `end_gaps` / `end_gap_max` (edge ends more than 1px off the outline
  their node is painted with: slanted, capped and rounded sides measured
  as drawn, not as their box), `lat_wiggles` / `lat_backtrack` (hooks,
  hairpins and dips across the flow, which `wiggles` only counts along
  it; a back-edge may overshoot once to get round), `own_frame_x` /
  `own_frame_len` (edges leaving the innermost frame holding both their
  ends), `band_pairs` / `band_len` (edges side by side 6–26px apart for
  more than 100px), `ink` (the painted share of the canvas), the idiom
  counts `idiom_ortho` / `idiom_scubic` / `idiom_spline` / `idiom_bow`
  (how each edge is drawn: orthogonal, one S-cubic, a waypoint spline, a
  bow) and `x_drawn` (every drawn crossing: `edge_edge_x` keeps its pair
  prune, which skips an exactly level or plumb edge — 8 crossings of
  `dense-td` static). `tests/quality.rs` gates them at today's fixture
  values (`DEFECT_BASELINE`, `INK_MEAN_MIN`), to be lowered as the
  defects are fixed. No rendering change.
- **`classDef default …` styles every flowchart node**, as in mermaid
  (report Q9). It used to be an ordinary class nobody carried, so the
  standard way to give a diagram a neutral look did nothing. It is now the
  bottom layer of every node's style: a node's own classes (`class`,
  `:::`) and `style` lines still win property by property, as mermaid
  compiles `default`, then the node's classes. A borderless shape (`text`,
  braces) takes only its text colour and keeps no box.
- **`style::cluster_style(depth)`, `style::CLUSTER_STYLES` and
  `style::CLUSTER_TITLE`**: the subgraph frame colours the SVG uses, for
  hosts that paint frames from the scene (`SceneCluster::depth`).
- **Colour themes** (report M10). flowmaid's semantic palette stays the
  default, byte for byte; mermaid's looks are options:
  `style::Theme::{Flowmaid, Mermaid, Neutral, Dark, Forest}` — mermaid's
  `default` (lavender `#ececff` nodes, `#9370db` borders, `#333333` lines),
  `neutral` (white nodes in one `#333333` ink), `dark` (light ink on a
  `#1e1f22` canvas) and `forest` (green nodes). Every diagram type takes
  them: flowchart and state nodes, frames, edges, heads, labels and notes;
  class boxes, ER tables and sequence participants in the theme's one node
  paint (as mermaid paints them) instead of an accent each; and the charts
  (pie, journey, timeline, git graph, sankey, mindmap, architecture) keep
  their categorical colours while their text, lines and canvas follow the
  theme. Every theme keeps text at 4.5:1 and lines and borders at 3:1 on
  what they are drawn over — the dark one included, where mermaid's own
  frame borders and edge-label text fall short; mermaid's `#aaaa33` frame
  and note borders are darkened, hue kept, to reach it. Frames still step
  a shade per nesting level. `style`, `classDef` and `linkStyle` colours
  win over any theme; a `style` fill without a `color` gets text that reads
  on it when a theme's ink would not (a pale highlight under the dark
  theme's light text). New: `SvgOptions::theme` (`Option<Theme>`),
  `style::Palette` (every colour a theme paints with, for hosts that paint
  a scene: `SvgOptions::palette()`), `Theme::from_name` / `name` / `ALL` /
  `palette`, `style::readable_on`. The advance writer takes an explicit
  theme too: lanes as its outermost frame, edges, text and chips in its
  colours, unless the diagram sets its own.
- **The theme a diagram names is honoured** (report P1: "theme from
  init/frontmatter ignored"). `%%{init: {"theme": "dark"}}%%` (also
  `%%{initialize: …}%%`, single quotes or bare words, over one line or
  several) and `theme:` under a YAML frontmatter's `config:` pick the
  theme, a directive winning over the frontmatter as in mermaid. Their
  `themeVariables` `background`, `primaryColor`, `primaryBorderColor`,
  `primaryTextColor`, `lineColor` and `textColor` recolour the matching
  roles (a `primaryColor` without a text colour gets text that reads on
  it). An unknown theme name is the default theme, without error, as in
  mermaid; `base` reads as `default`, `neo` as `neutral` and `neo-dark` as
  `dark`. An explicit `SvgOptions::theme` beats the source — its theme and
  its variables alike; `Some(Theme::Flowmaid)` renders a themed source in
  flowmaid's own colours. `render_svg` / `render_svg_advanced` read the
  source themselves; `SvgOptions::with_source_theme(source)` does it for
  callers that parse first and render through `render::*_with`.
- **`flowmaid --theme <name>`** (`flowmaid`, `default`, `neutral`, `dark`,
  `forest`) picks a theme for every input mode, beating one the source
  names; an unknown name warns and renders the default theme. Without the
  flag the CLI now honours the source's theme.

### Changed

- **Labelled gaps keep their labels off the arrowhead; ends meet their
  sides in the middle** (report M3, §2.4, §2.6). In a flowchart or state
  diagram a gap between adjacent layers that carries an edge label grows
  to hold the label, an arrowhead and a stub either side of it: 72 px
  down the page for a one-line label (the 60 px gap used to stay, a
  20 px chip swallowing a third of it and the edge reading as two hooks),
  and along LR / RL the label's width, the head (both heads of a `<-->`
  edge, whose label otherwise stepped above its line) and a clearance
  either side (the head used to be left out); there a label on its line sits
  centred on the run clear of its arrowhead, so the clearance falls at
  both ends of its chip (at the curve's middle the chip stopped 3-4 px
  short of the head, which seemed to grow out of it). So does the gap
  between two composite states (or subgraphs) stacked one after the
  other when a labelled transition between them is drawn from border to
  border: such a gap stayed about 18 px whenever the transition's
  stand-in ran on to members deeper inside a box, and its chip covered
  the whole edge and its arrowhead. A styled edge's
  LR / RL gap (dotted, thick, animated, or `linkStyle`-painted with a
  colour, a width other than the plain 2 px, or a dash; `linkStyle
  default stroke-width:2px` draws plain and leaves a plain gap) also
  keeps a run of its stroke in sight either
  side of the chip: 15 px, or two periods of a longer dash (the chip
  used to leave about 6 px, one dash of a dotted edge, and a thick or
  coloured edge read as plain); where a drag brings the ends nearer than
  that, the label steps beside its line instead of hiding the stroke. A
  plain edge's gap is unchanged. On a straight line across the page a
  head keeps a label only its own length (and 3 px) away: a `curve:
  linear` or `step` edge's label no longer steps beside its line (the
  head's room took the whole line), and `route()` keeps such a label on
  its line where `scene()` does (its straight curve's sparse samples
  near the ends made the head 21 px long, so a 1 px drag moved the
  label 20 px); class and ER relations, whose painters draw their own
  end glyphs, keep their labels' distance from those glyphs as before
  (their output is unchanged). A decision's branch label sits in
  the middle of its curve, where the S runs straight, instead of in the
  half that turns into its target. So does a hub's (a node with more
  ends) where the drawing runs down the page: the gap grows (by up to
  48 px) until the label, centred on its curve's middle, clears the
  fan's other curves (a hub's `express` sat on the bend 6 px off its
  head, its middle crossed by a sibling's curve); a fan too crowded for
  that, or with parallel twins, keeps its gap and its labels keep to the
  half away from the hub. A label the first placement pass moved aside
  (it runs before a fan's ends are spread) returns to its curve's middle
  once that spot is clear: a decision fan's `thick` stayed 3 px off its
  head after its sibling had moved 30 px away. An edge end alone on its box side
  meets that side in the middle (long-labels' arrivals landed up to
  44 px off their targets' centres, and the flow through a node jogged);
  three or more ends on one box side are spaced evenly, centred where
  their edges head (fanout's Aggregator took 14 / 29 / 29 / 14 px), and
  a comb of arrowheads keeps a clear gap between its heads; when
  ends must make room, the ends of straight edges keep their place and a
  back-edge's give way; and a 1:1 pair on facing sides a few px apart
  along them is drawn straight, also after the router re-spaced a side
  it changed (advanced's `Gate --> Auth` was left 2.9 px off straight).
  Parallel edges keep their own spacing.
  In a drag (`route_partial`) the ends of the edges the drag keeps hold
  their places: a side whose every end the drag keeps is left exactly as
  drawn, a side is combed only round its kept ends, and a redrawn end
  that would throw a kept one more than half a port spacing takes the
  nearest free spot beside the kept fan instead, so a 1 px drag never
  re-spaces the fan of a node it does not touch (a state choice's
  labelled twins, whose slant asks for more than the port spacing, used
  to swap across their sibling on every drag of any node). An edge the
  drag keeps because it merely passes near the dragged node holds its
  ends too, and is rerouted only for a node, frame or title it now hits
  or a run on top of another edge, never for spacing alone (its ends
  used to be re-spaced by `route()`'s
  rules: a 1 px drag of a note card beside one threw it 22 px; over
  dense-td's and bench-75's drags 17 and 18 such jumps, now 3 and 15).
  A drag that
  falls back to a full `route()` (a composite state drawn wider than its
  members sends every drag there) draws the fans as `route()` does. A
  state note card's link holds its end whatever else shares its node's
  side (an even spread never pushes it aside), and keeps the router's
  corners, so `scene()` and `route()` draw an elbow or straight link
  alike (its elbow ends used to sit 7-18 px apart in the two, a straight
  one 4 px); a link the router redrew round something may still take
  another course in a full `route()`. A drag (`route_partial`) keeps a
  note link exactly as drawn while neither its card nor its state moves
  (unless the dragged node now lies across it), and carries it along
  when one of them moves up to 8 px, also when the drag is redrawn by a
  full `route()`; a 1 px drag used to throw it 20-70 px in about one
  composite-state diagram in ten. Class and ER diagrams,
  whose painters set their own ends, are unchanged. The layout search
  judges a candidate on the old depths, so the head room never changes
  a layering or ordering choice.
- **No dead room under a subgraph's first row** (report M8, §2.8). A
  box's title strip now takes its room only above the box's first row
  (below it in BT, the screen top), so the next row inside follows at the
  usual layer gap; the strip used to be reserved on both sides of the
  row, leaving 26 px of empty band under every box's first row. Titles
  are still never struck. Where an edge runs sideways across a gap into
  (or out of) a box, the gap keeps the box's border clear of the run's
  middle, so the curve crosses the border instead of riding it (the
  strip used to give that room by chance: advanced's `Gate ==> Job
  Queue` would otherwise run along Async Workers' top); a straight drop
  into a box keeps the plain gap (subgraph 786 -> 758 px tall, advanced
  1 267 -> 1 236, dense-td 1 823 -> 1 746). In the static scene, two
  unrelated edges left side by side closer than the edge spacing get one
  moved clear (a free curve slid along the flow, a router leg across its
  channel) where that costs nothing else, and an end's straight run into
  its arrowhead is left out where it would swing the curve into a box it
  passes beside (it is squared at paint time instead). A path whose one
  step lies between its two port legs is drawn straight where both ports
  can slide onto a line their sides share (BT, a port slid off a frame's
  title chip left a 29 px step right under the head, on the border of the
  frame round its node). `route()` no longer threads a channel between
  two boxes closer than its two 16 px steps: the step out of one passed
  the step into the other and the path doubled back on itself; such an
  edge starts as the static scene's direct curve.
- **Long node labels wrap** (report M7, §2.12). A flowchart or state
  label that breaks none of its own lines now wraps at 200 px (mermaid's
  `flowchart.wrappingWidth` default) instead of stretching its node into
  a banner: long-labels was 672 px wide with a 616 × 65 sliver of a
  diamond, and is 406 px now (mermaid: 358). It breaks at its spaces,
  and between CJK characters, which need none (never before closing
  punctuation or a small kana); a word is never split — one wider than
  the width keeps its line, the other lines may fill up to it, and a
  lone word beside it joins it instead of being stranded. The lines are
  evened out, so no word is left alone on the last ("Return documents /
  to the applicant"), and `<b>` / `<i>` markup wraps too, its tags
  re-opened on each line. A label with a `<br/>` keeps exactly its own
  lines, so the dense diagrams mermaid turns into 4–8-line towers stay as
  written (one node of the dense fixtures wraps, into two lines). The
  width is set with `%%{init: {"flowchart": {"wrappingWidth": N}}}%%` or
  `wrappingWidth: N` under `config.flowchart` in the frontmatter (mermaid
  12.2 draws its node labels at 120; at 120 or 150 a dense drawing's
  three- and four-word labels wrap too and reshuffle its layering), and
  survives `to_mermaid`. Circles grow both ways with their text, so they
  wrap at the width / 1.6, as diamonds do (below): "A circle with a long
  label inside" is a 126 px circle of two lines, not a 238 px one. The
  wrap is layout only: the model's `Node::label` and `to_mermaid` keep a
  plain label as written, the scene's node label (`SceneNode::label`,
  what hosts paint) carries the drawn lines, and the node is sized for
  them. An embedder measuring with a real font sizes nodes with
  `layout::intrinsic_size_wrapped(node, g.wrapping_width(), measure)`
  and passes the same measure to the new `scene::scene_sized_with` /
  `scene::route_sized_with`, whose label lines are the ones its boxes
  were sized for (`scene_sized` / `route_sized` wrap with the built-in
  estimate). Markdown node labels wrap the same way at the same width
  (a fixed 175 px greedy before), each of their lines on its own; their
  lines are broken as they are lowered, so `Node::label` holds them, but
  `to_mermaid` writes the markdown back as written and
  `Graph::set_wrapping_width` lowers it again at the new width. Each
  label is wrapped once per `scene()` / `route()` / `route_partial()`
  call, and a drag's frames reuse the wrapped labels, so dragging long
  labels costs no more than before. New: `layout::WRAP_WIDTH`,
  `layout::wrap_label`, `layout::intrinsic_size_wrapped`,
  `scene::scene_sized_with`, `scene::route_sized_with`,
  `Graph::wrapping_width`, `Graph::set_wrapping_width` (`None` keeps
  every label on its written lines, as class and ER boxes do). Edge
  labels and subgraph titles stay on one line.
- **Long decision labels wrap into diamonds no flatter than 1.6 : 1**
  (report §2.12, `layout::DIAMOND_ASPECT_MAX`). A rhombus is 1.6 times
  as wide as its text, so a diamond's label wraps at the width / 1.6
  (125 px by default: a decision is then no wider than a box wrapping at
  200), and takes a line more while that keeps the rhombus within 1.6 : 1
  at its text's own height (long-labels' question: four even lines in a
  220 × 151 rhombus; "Payment approved?" two lines in 145 × 94). Short
  labels keep their compact one-line diamonds, as before (`A{ok?}` 80 ×
  65, fanout's "All succeeded?" 192 × 65), and a label-less branch point
  its small square; only a single word too long to wrap grows the
  rhombus taller to the cap instead of into a sliver.
- **Back-edges run in orthogonal lanes, as in mermaid** (report §2.2,
  Q4 + M4). A flowchart or state edge running against the flow used to be
  one wide cubic "bow" round every node on the layers it spans, its own
  ends included, entering its target at 13–17° and often under the box.
  It now leaves its source square out of the side facing upstream, runs
  in a lane just past what lies *between* its ends (the layers strictly
  between them, and anything on an end's layer that reaches into the
  band), and enters its target square, with rounded corners delivered as
  densely sampled `SceneEdge::waypoints` (router style, so a host's spline
  through them draws the same path; `bezier` is a cubic through the lane's
  corners). The lane keeps 24 px plus half its label from what it passes,
  takes the spot that crosses fewest edges (then the shorter way round),
  never threads a gap between nodes, and nests with other lanes without
  crossing their legs: lanes from ends stacked on one layer into one node
  run side by side straight out of their ends and turn in one after the
  other, and lanes nested round each other are dealt out so the end
  nearest their side takes the outermost lane and the shortest stub;
  lanes of edges between the same two ends leave and enter in that order
  too, the outermost nearest the lane (x6: two `Gamma -> Alpha` lanes
  crossed twice in `route()`). A lane counts the lanes planned before it
  among the edges it may cross, and of two sides that cost the same takes
  the one the lanes sharing an end with it took, so `scene()` and
  `route()` pick the same sides (x2-nested-backs: `fail` and `rollback`
  swapped sides on the first drag, and the static `rollback` crossed
  `retry`'s lane). `route()` judges a forward edge that runs through a box
  as drawn round it — as the layout's channel and the router draw it — and
  a straight one lying along the lane as on it, not crossed (a lane jumped
  sides on the first drag where a forward edge's chord ran through a box
  between its ends, or ran on top of such a chord).
  Where it meets an end another edge also uses, the lane is judged by
  where that edge heads, so it never turns across an edge arriving beside
  it: the state `retry` loop runs straight up out of `Rejected` round the
  outside, crossing nothing (it ran between the Validating frame and
  `Rejected`, across `invalid`). A lane running straight into its
  target's busy side counts the edges leaving beside it, and a leg out of
  a member of a frame the lane leaves runs a stub past that frame's
  border instead of along it. When another edge fans out of (or into) an
  end toward the lane — a hub — the lane meets that end on its side
  facing the lane, the lanes meeting one side one after the other, when
  the lane passes outside the end itself by 24 px (a lane within the
  end's breadth ran on along it through the box and turned to its flank
  from inside, the arrowhead hidden under the node and pointing out:
  `rollback` into `Check queue` in an RL chart, `Check -> c` in an LR
  state choice). A lane meets a hexagon or parallelogram on the flat run
  of its side, off the slant (advanced's `fail` lane put its head half
  over Developer's corner), and its end stays on its side when the side
  is over-full: the ports stage moves other ends round the corner, never
  a lane's, whose last leg it would swing in at a slant. The
  router takes the lanes first, so the forward edges route round them,
  and in `scene()` an edge it searches for riding a frame border or
  cramped searches on past a first candidate that does not beat it
  (bench-75's `svc4 -> logs` rode the app frame's border for 99 px).
  demo is 321 px wide (was 383), back-edge 290 (351), fanout's `no` loop
  goes round the outside, and the flow corpus crosses fewer edges (524 ->
  505 static, 519 -> 508 in `route()`). The same rule runs in `scene()`,
  in the layout's own estimate of the drawing it centres (so it reserves
  exactly the lane's room) and in `route()` / `route_partial()`
  (O(nodes + edges) per back-edge, inside the drag budget).
- **A back-edge with nothing between its ends crosses the gap** like a
  forward edge, a reversed S out of its source's flow-in side — a 2-cycle
  (`A --> B`, `B --> A`) draws its two edges side by side, uncrossed, in
  every direction, both labels in the gap (the layout fits the gap to
  the return edge's label too). lr is 226 px tall (was 299, the return
  edge a V-shaped loop below the row); the twins' ports keep their drawn
  order at both ends, and the pair counts as one link when the layout
  aligns the two nodes. In LR / RL a labelled 2-cycle's two curves bow
  apart by a label's height, so each label rides its own line (wide-labels'
  return label covered its twin near Client) — in a short gap less, so
  each end still leaves and enters within 9.5° of square, and the ports
  stage moves a control that runs straight out of an end along with it
  (state `lr_right`'s return head entered `Draft` at 30°). Where the
  twins' ends lie far apart across a short gap, their middles ran nearly
  across the flow only a port spacing times the slope apart — a single
  thick band (state r215: 60 px within 6 px), or the router took the
  return edge off its twin and ran it beside a note link — so the return
  curve now moves its middle away along the flow, by lengthening the
  tangent at the end it moves from: its twin and the forward edge's
  course stay as they are, both ends still leave and enter square, and a
  labelled return edge moves far enough for its label to keep off the
  twin. Twins already bent hard into an end, and a return edge among
  more parallel edges between the same two nodes, keep their course, and
  the router reroutes them as before. A back-edge whose ends lie
  more than 450 px apart across the flow takes a lane instead: a reversed S
  would sweep along the gap through every edge there and meet its end at a
  slant (bench-75's `svc2 -> db` entered `db` at 71° in `route()`). On a
  diamond or circle such an end stays on the part of the border facing
  along the flow, where the ports stage spaces it from its twin's (a
  2-cycle into a diamond put its head on its twin's start, on the
  diamond's flank).
- **An LR / RL back-edge's label takes its height across the flow**, not
  its width: wide-labels is 160 px tall (was 413, the loop under the row
  sized by a 337 px label).
- **An edge between two members of a subgraph stays inside it**: the
  frame grows over a back-edge's lane and its label (advanced's `fail`
  edge bulged out of CI/CD) — in `route()` and `route_partial()` too, so
  a labelled loop inside nested boxes no longer jumps out of both frames
  on the first drag — and the router prices any path that leaves the
  innermost frame holding both its ends right after a foreign frame or
  title chip it enters, ahead of a backtrack or a crossing (never a
  reason to reroute on its own, but of the paths a reroute weighs the one
  that stays home wins: a member's edge to its own box's entry member no
  longer leaves the box through its bottom and comes back in, 798 px out,
  in `route()`).
- **Self-loops keep their room** (report P0 #13): the layout keeps a
  looped node's loop (and 12 px) clear of its high-side neighbour —
  widening the gap only by what the loop reaches past it (stress is 269
  px wide, 221 before, 293 while the whole reach was added) — so a
  long edge's channel beside it no longer runs through the loop's apex
  (stress: `A ==> D`), and a back-edge's lane clears the loop too: it
  never meets an end on the flank that end loops on, but crosses its flow
  side there instead (a lane into a looped hub turned in through the loop,
  its head on the loop's own). The
  router treats every self-loop as an obstacle, so `route()` keeps other
  edges off it as well (stress's `A ==> D` ran 5 px from `B`'s loop on a
  drag). `route()` draws a loop on the side `scene()` does — in LR / RL
  below its node, not on the screen's right, where its node's edges
  leave (x6: a loop hidden under three parallel edges) — and a drag that
  crowds that side moves it to the free one. A node's loops stack 16 px
  apart along its side, labelled or not (their labels sit past their
  apexes), each starting and ending on the border: a stack longer than
  the side (three loops on a 38 px box overhung it by 5 px) is squeezed
  evenly onto it, in order, short of its corners.
- **A labelled parallel edge keeps its label off its twin** (report
  P0 #13): in TD / BT, parallel edges next to a labelled one leave
  half the label's width plus 15 px between their lines (self-loops
  excepted: they stack along their node's side; a 16 px gap put
  stress's `parallel` label on the unlabelled edge), and a label both
  lines touch counts as the one whose line runs nearer its centre — an
  unlabelled line only: a labelled one carries its own label, so a
  `<<choice>>`'s middle twin label keeps its spot beside its line
  instead of moving onto it between both neighbours (state `twins3`).
  In LR / RL a gap holding a label on an edge of a node a lane leaves
  or enters by a leg across that gap widens to keep the legs clear
  (x6-rl-loops: `forward` and `parallel` lay over two lanes' legs).
- **Class and ER diagrams follow the same back-edge, 2-cycle, parallel
  label and loop rules**, as they ride the flowchart layout and scene:
  a relation against the flow of a cyclic diagram comes as a lane the
  class layout keeps orthogonal, a 2-cycle's two lines and labels stand
  apart (ER `works in` / `employs` no longer read as one band), a TB / BT
  class's labelled parallel relations leave room for their labels
  between their lines, a class's self-relations keep their room beside
  it (nine self-relations on one class ran into both its neighbours), and fewer
  relations are left on their curves (399 -> 346 over the class test
  inputs, 456 -> 385 in `route()`). A dense cyclic diagram can grow:
  seven classes each related both ways to every other are 1473 px wide
  (was 1027). There, a routed relation whose end moved used to slide a
  leg along the square exit of another class's last end on that face,
  which then had no way out and kept its curve — a sweep across the
  drawing's orthogonal lines; such a slide is now refused and the relation
  stays as routed.

- **One arrowhead size for every flowchart edge, sharper and square onto
  the node** (report §2.3, Q1 + M1). Every end glyph — the arrowhead at
  either end, the cross and the circle — is now 11 px in user space
  (`markerUnits="userSpaceOnUse"`), so a thick `==>` edge no longer draws
  a head twice the size (about 22 px) and a `linkStyle stroke-width` edge
  up to about 6 px shares the head too. The head is the wider
  `M 0 0 L 10 5 L 0 10 z` triangle. The SVG painter stops the stroke half
  a head short under an arrowhead — a `linkStyle` stroke wider than that
  its own width short — with `refX` putting the tip back exactly on the
  node border, so the butt end of the stroke no longer pokes out beside
  the tip and the tip no longer overshoots into the node. Over a stroke so
  wide the head would no longer hold its cut, the corner onto the straight
  run past it and half the stroke there, the head grows to just that
  (`width + run + width / 2` px, the run past the cut a quarter of the
  width: 14 px for 8 px, 24.5 px for 14 px, 42 px for 24 px; a 14 px
  stroke used to end in a butt wider than its 11 px head, notched where it
  met a 1.5 px run), its stroke runs straight through it, bending into the
  run within half its width of the curve. Where a curve turns too hard
  over its last stretch for such a run along its end tangent (a back-edge
  bow turning into its node a few px out, a routed lane turning up just
  short of the end, a tight S, a self-loop under a very wide stroke), the
  head turns with it: the stroke runs straight into the end along the
  chord from where the curve first lies a run's length away, so the tip
  stays on the border — a 24 px stroke's head used to face along the
  curve's tangent at its cut, its tip up to 19 px off the node (37 px
  mid-drag), beside it instead of on it, with ink picking did not reach.
  A curve too short or too curled even for that (nodes all but touching
  mid-drag) is cut no deeper than the straight run it ends in, so its tip
  still lands on the end. The same holds for mermaid's `step`,
  `stepBefore` and `stepAfter` curves (`e1@{ curve: step }`, `linkStyle …
  interpolate step`), whose last leg ends at a corner: a head faces along
  that leg, or turns with the step where the leg is shorter than the head
  needs, with its tip on the border in `scene()`, `route()` and every drag
  frame, and picking reaches its ink. On a curve too short
  to lose its cut (nodes a few px apart mid-drag, stroked whole) a head
  is cut nowhere, its tip on the curve's end, and shrinks onto its share
  of the curve (left out under 1 px), instead of reaching its usual cut
  past the curve's end into the node, where picking did not see it. Every glyph faces along
  its curve's own end tangent (square to the side wherever the curve
  arrives square): the painter ends a curve that still turns there in a
  straight run along that tangent, bending into it within a pixel of the
  curve, so the stroke reaches the head's base already heading its way;
  a curve that swings in from the side too hard for that (a wide fan's
  outer branches, an S-curve whose short end handle only turns square in
  its last pixels) leaves its curve where the line to the head touches it
  and runs on straight into the head — no S where it leaves the curve, no
  hump before the head — its head still square with the tip on the
  border, and one that slips in under the head first keeps its own curve
  up to there. A long edge's spline whose
  last channel leg slanted into its node gets a straight stub along the
  side's normal in `SceneEdge::waypoints` (so hosts draw it too), unless
  the stub would bring it nearer a node or along another edge than the
  routing left it, and a route the router draws into a head grown past
  11 px takes a stub long enough to hold it where that costs about the
  same way round (a 16 px `linkStyle` edge turned into its node 14 px
  out under a 28 px head, which hooked past the side into it, in
  `route()`). The squared ends and the cut are the SVG painter's:
  `SceneEdge::bezier` is unchanged and still ends on the border (hosts draw
  their own heads along its end tangent), the painted curve stays within a
  pixel of it outside the head beyond two head lengths of the tip, and
  `Scene::edge_at` / `hits_in_rect` follow the painted stroke — at their
  old speed: `to_svg` squares each end once (the crossing casing reuses
  the strokes it paints), and picking squares an end only where that can
  change the answer (near its tip, close to the curve), so a marquee or a
  pointer away from the arrowheads costs what it did. Marker ids:
  a `linkStyle` width no longer needs a size variant, so the `-u` ids
  (`arrow-u`, `arrow-u__<colour>`) are gone — a coloured end is
  `<base id>_<colour>` (`arrow__ff3`), a stroke wider than 5.5 px gets
  `<base id>-t<width>` (the head set further ahead), a head not 11 px long
  adds `-s<length>` (`arrow-t8-s13_5`; a shrunk one `arrow-t0-s4_1`), and
  an unstyled one keeps its base id. Arrowheads standing side by side
  closer than a head and 1.5 px apart (an over-full side's ports, about
  10 px apart) are drawn narrower, `<base id>-w<width>` (`arrow-w8_5`,
  never under 6 px nor too narrow to cover the stroke's end), so they
  keep a gap instead of running together into one saw-tooth band. The
  advance painter draws the same head and cut, its last stretch along
  the route's last leg however short that leg. A crossing gap is no longer cut within a head and a gap's
  radius of an edge end, where it could bite the arrowhead.
- **Stroke tokens** (report Q10): edges are 2 px (thick 3.5 px, from
  1.7 / 3.4) and node outlines 1.8 px (from 1.6, the cylinder's lid, the
  subroutine's bars and a final state's ring included). The canvas keeps
  its 28 px padding — the scene's own gutter — rather than Q10's 16 px:
  `to_svg` pads exactly as `Scene` coordinates, `width` and `height` do,
  so a host drawing the scene sees the SVG's canvas, and moving every
  laid-out coordinate by 12 px would flip the router's float-exact
  tie-breaks (a sixth of the test graphs reroute).
- **Quality yardstick** (`quality::Metrics`): `end_tilt` judges each end
  glyph's heading as painted (along the stroke cut short under it) and
  reads frame ends either way across the border; new `end_kink` (appended
  after `x_drawn`) counts glyph ends whose stroke meets the head's base
  more than 10° off square. The yardstick measures the painted strokes
  (squared glyph ends included), as the crossing casing cuts its gaps in
  them; `quality::ARROW_LEN` follows the head size (11 px).
- **Class hierarchies read top-down, like mermaid and UML.** Relations are
  laid out in source order (left operand first), so in `Animal <|-- Dog`
  the parent sits above the child. Before, parents, interfaces and wholes
  were drawn below their children. That inverted order also caused a false
  cycle, a giant back-edge arc (`charges` in the showcase) and a crossing,
  which are gone too. Scene edges still run `from` → `to`, with the glyph
  at the end, so hosts paint them as before. `ClassRel::head_left` records
  the source order.
- **Class edges are orthogonal with rounded corners, as in mermaid.** Each
  edge goes straight down when it can, takes a single jog otherwise, and
  runs a lane around the boxes for a cycle (or, after a drag, around boxes
  that end up in its way). Ends spread along the faces, away from the
  corners, and meet them square. An orthogonal route never lies along
  another edge's line: when no lane is free, the edge keeps its curve. Jogs
  that share a gap are stacked again in nesting order once all are drawn,
  and the rank gap grows to hold a wide fan's nested jogs, about 14px
  apart. A fan too wide for its parent's face sends its outermost legs to
  the side faces. So a class with up to about a dozen subclasses, or five
  labelled relations into one class, draws without a crossing, as in
  mermaid. Crowded fan-ins (six or more classes pointing at one) can still
  cross: 4 times for six plain ones, up to 12 times for ten labelled ones
  with cardinalities. Much wider fans (twenty or more subclasses) cross
  many times, about 18 for 45 subclasses, where a leg with no free lane
  keeps a diagonal curve across the others. An end whose spread place sits
  a few px beside another route's lane moves just clear of it instead of
  leaving its edge on a curve. A label stays clear of the other routes'
  corners, and a label a later jog runs through moves along its own line. A
  routed edge that would enter its end glyph on a stub shorter than the
  glyph is routed again. Routes come as router-style waypoints, so a host's
  spline draws the same path.
- **Class layout follows dagre where it reads better.** A class
  hierarchy's children stay in one row under their parent (leaf
  staggering, which interleaved the two rows' legs on the parent's face, is
  off for class diagrams). A source ranks just above its nearest target
  instead of on the first rank, so a `note for` sits just above its class
  instead of in the top row with a long connector, and a class pointing at
  one deep in the diagram sits next to it.
- **Class end glyphs and labels.** Glyphs follow the drawn line and are
  painted over the boxes, so a head is never hidden under its box. Ends
  sharing a face spread by their glyphs' widths and keep room for each
  cardinality on the side it takes, so triangles, diamonds and
  cardinalities sit apart instead of overlapping. A box whose face must
  hold many ends grows along it (wider in TB/BT, taller in LR/RL).
  Cardinalities sit beside their end, past the glyph, clear of lines,
  glyphs, boxes, labels and each other, in every direction and on a crowded
  face, nearer their own end than any other. A diagram with labels or
  cardinalities gets an 84px rank gap. In LR/RL, a gap with a label also
  grows to fit the glyph and cardinalities at each end.
- **Class self-relations.** A class with two or more self-relations draws
  them on alternate sides, and loops sharing a side nest, their end glyphs
  apart, the loops with cardinalities outermost so each cardinality sits by
  its own end. Before, the layout stacked them on one side, each starting
  where the last ended, so the loops wound round each other. Loops whose
  side would run into another box (a sibling close beside the class) or
  over another relation's end move to a clear face; past four loops on
  such a class, a loop can still pass under the sibling. A loop's label
  sits past its loop, the labels of one side in a row (a lone loop's label
  used to sit on the loop, hiding most of it on a small box), and the
  automatic layout's canvas grows to hold a loop moved to the left or top.
- **Class members read as mermaid shows them:** `+total() : Money`, with
  `" : "` before the return type (it used to be dropped).
- **Class boxes:** the name band is rounded only at the top, dividers use
  the class accent instead of a pale hairline, and the border is drawn on
  top of everything. Compartments are padded (`COMP_PAD` 4px), and empty
  compartments are taller (`EMPTY_H`, see **Breaking**), so they read as
  compartments.
- **Class `note` lines are checked as mermaid checks them.** `note` without
  text, and `note for` without a class name, are parse errors now. Before,
  flowmaid skipped every `note` line silently. Mermaid rejects both.
- **`<<choice>>` is a small 28×28 diamond**, mermaid's size, instead of an
  empty 80×64.6 one. The rule applies to any diamond with no text (a
  flowchart `A{ }` too): the larger minimum only exists to fit a label.
  Diamonds with labels are unchanged.
- **Fork/join bars span their branches, and the branches drop straight.** A
  bar was a fixed 60×8 rect, so its branches to states about 120px apart
  were S-curves, and a fork's single incoming edge landed 18px off centre,
  in line with one branch. A bar is now stretched to reach every state on
  its busier side. Each branch meets it directly above or below its state,
  and a bar's single incoming or outgoing edge meets it at the middle. In
  `LR`/`RL` the bar stands upright, as in mermaid. The static scene and
  `route` / `route_partial` fit bars the same way, so dragging never
  resizes a bar. Fitting is idempotent: `fold::scene_compact` and a host
  handing `route_sized` the sizes it drew get the same bars, also when a
  bar is a branch of another bar (`f --> j`, nested forks, which now drop
  straight too). Applies to flowchart `@{ shape: fork }` nodes too. A
  composite state on a bar counts as a branch (sized from its members), and
  a note beside a bar does not: the bar centres over its branches and the
  card sits beside them, joined to the bar's end.
- **A `<<choice>>`'s branch labels sit by their targets, in rows.** The
  small diamond's branches leave it a few px apart, so a label kept at the
  middle of its line sat on a sibling's line and read as the wrong
  transition. A choice's labels (any unlabelled diamond's, a flowchart
  `A{ }` too) now stack in rows across the far part of their lines, where
  the branches have spread apart: each on its own line, clear of the other
  lines, and at least 20px from a sibling beside it. The gap after a choice
  grows just enough for the rows. Two transitions to one state, whose lines
  run side by side, put their labels just beside their lines, one each
  side, also among more branches. In `TB`/`BT` such a state is spaced for a
  label either side of the pair, and labels too wide for any row spread
  their states apart so they sit side by side, as in mermaid. A choice
  dragged so close to its targets that the rows run out steps its labels
  beside their lines. Where even that finds no clean spot, a label can
  still touch a sibling's line: in `LR`/`RL`, a label longer than the
  stretch where the branches have spread apart (its states are not spread
  for it), or after a drag toward the targets; and with three transitions
  to one state, whose lines run too close for a label between them, the
  middle label lies over a neighbour's line. The static scene, `route` and
  `route_partial` agree. Flowcharts without such a diamond are unchanged.
- **Tooltips for choices and bars name the state.** A `<<choice>>` now has
  a `<title>` (its id, where it had none), and fork/join bars are titled by
  id (`forked`, `joined`) instead of "fork/join".
- **Dotted edges read as dotted** (report Q9). `-.->` and `-.-` were drawn
  with `5 4` dashes, which read as dashed; they are now dots one stroke
  long a stroke and a half apart — `stroke-dasharray="2 3"` at the 2 px
  edge (mermaid draws `2 2`). The pattern scales with the stroke, so a
  `linkStyle … stroke-width:4px` dotted edge keeps the look (`4 6`) instead
  of turning into stripes; a `linkStyle` / `classDef` `stroke-dasharray`
  still wins. The advance writer draws the same dots.
- **Sibling edge labels keep 20 px apart** (report Q14). The labels of
  edges out of one node (or into one) whose other ends sit side by side —
  a decision's `valid` / `invalid` — could sit 4 px apart and read as one
  phrase ("valid invalid"). The label stage now keeps such siblings
  20 px apart, side by side or stacked, as a `<<choice>>`'s fan already
  kept them, in
  `scene()`, `route()` and `route_partial()` alike, sliding a label along
  its line or stepping it just beside it as for any other obstacle; the
  layout is unchanged. A `<<choice>>`'s fan keeps its own rows, and in a
  busy hub this ranks with the other soft obstacles (a label still never
  covers a node, a head or another label to get it), so a dozen labels
  out of one node can still sit closer.
- **Cylinders read as drums** (report Q7). The lid is filled like the
  body (the drum used to run under the lid's front arc, so the canvas
  showed through the lid), its depth follows the width as in mermaid
  (`rx / (2.5 + w / 50)`: 7.5 px on the narrowest drum, up to 10 px from
  about 80 px wide; it was a fixed 8 px) and the label sits in the body
  under the lid (0.75 of the lid's depth below the box centre) instead
  of up against its rim. Node sizes are unchanged. A `style` /
  `classDef` `stroke-width` now reaches the lid's front arc and a
  subroutine's bars (and a final state's ring), which kept the default
  width. An edge end on a cylinder's top or bottom now meets the drum's
  arc instead of the box side, in `scene()`, `route()` and every drag
  frame (it floated up to 4 px above the lid's back arc, or below the
  bottom arc, off the middle). The advance writer draws the same drum.
- **Nested subgraph frames read apart, and their borders read at all**
  (report Q6). Every frame used to be the same `#f7f8fd` with a `#c9cfe8`
  border, 1.55:1 on the white canvas, so nesting was hard to see and edges
  ended on barely visible lines. Each nesting depth now takes a cool grey a
  step deeper (four steps, then the deepest), with a border at least 3:1
  on the canvas, on the frame round it and on its own fill; a title's chip
  takes its frame's fill and the title ink is `#4a5070` (5.7:1 or better
  on every depth; `#6a7086` fell under 4.5:1 on a nested frame). State
  diagram composites draw the same way. Layout and titles' placement are
  unchanged; titles still paint after the edges, never struck.
- **Crossing gaps no longer make a line look broken** (report Q15,
  §2.10). Which line of a crossing goes under was chosen crossing by
  crossing to keep gaps sparse, so a line crossing two others a few px
  apart could go under the first and over the second — a gap, a stroke
  and the other line's gap in a row, which reads as a break (fanout's
  loop-back did, 14 px apart). Crossings on one line closer than 25 px
  are now one cluster, and the line takes one role across it — the role
  most of them already gave it (a tie: under for a back-edge, else over,
  so the line stays whole) — wherever that chains no gaps into a dashed
  look and piles no line with more gaps than the busiest already had
  (quality fixtures: 109 | 138 such flips static | routed -> 76 | 99,
  dense-lr 6 -> 1, dense-td 13 -> 2; the rest sit on bench-75's busiest
  bands). A line shorter than three dash periods (180 px) now also hands
  its extra gaps to the longer lines crossing it where that dashes
  nothing, so a short edge under two long sweeps is cut once, not twice
  (a back-edge keeps its gaps, going under by preference).
- **Breaking** (needs a **minor** bump). Nothing public is removed or
  renamed, and every function keeps its signature. What breaks, and how to
  migrate:
  - **Class structs gain fields and become `#[non_exhaustive]`:**
    `model::Class`, `model::ClassRel`, `class::ClassBox`, `class::ClassRow`
    and `class::ClassScene`. Outside the crate a struct literal and a
    pattern without `..` no longer compile. Get a `Class` from
    `ClassDiagram::ensure_class` and build a relation with `ClassRel::new`,
    then assign the fields. The `class` structs come from `class::scene()`
    / `class::route()`; reading and assigning their fields still works, and
    to change one, clone it and assign (struct update syntax is refused).
    `ClassDiagram` gains `direction` and `notes` too, but it already had a
    private field, so this changes nothing for it.
  - **Class scenes hold notes:** with notes, `ClassScene::scene` has more
    nodes than `boxes` and more edges than `rels`. Notes and their
    connectors come after the classes and relationships. A host that
    indexes `cs.boxes[i]` or `cs.rels[j]` for every scene node or edge must
    stop at `boxes.len()` / `rels.len()`, or zip the lists. A host that
    paints no notes can clear `ClassDiagram::notes` before `class::scene` /
    `class::route` and get the 0.33 shape.
  - **State graphs hold notes:** a parsed state diagram's `Graph` (and so
    its scene) now has a node per note (a `Shape::Rect` painted in
    `NOTE_STYLE`, id `__note_<k>` unless the source names it) and a
    `DottedOpen` edge joining it to its state. A host that treats every
    node as a state should skip those cards.
  - **Public constants with a new value or meaning:** `class::EMPTY_H` is
    12 (was 8). `class::HEADER_H` (28) is now the name band without
    stereotype lines; `ClassBox::header_h()` adds `ANNOTATION_H` per line.
    A member compartment is `class::compartment_h(rows)` tall, `rows ×
    ROW_H` plus `COMP_PAD` above and below.
  - **Two-way relations and lollipops:** `model::RelKind` gains the
    variant `Lollipop`, so an exhaustive `match` on it needs an arm (or
    `_`). `class::RelStyle` gains `from_kind` and becomes
    `#[non_exhaustive]` (it comes from `class::scene()` / `class::route()`;
    read its fields). `class::Head` gains `circle`: a struct literal must
    name it or end in `..Default::default()`, and a painter should draw it
    (a hollow circle) or lollipops show no glyph. A painter that draws only
    `rel_head` misses the second glyph of a two-way relation: draw
    `class::rel_tail` too. A lollipop interface is a class
    (`Class::lollipop`, `ClassBox::lollipop`) whose box is not drawn, only
    its name; a host that paints every `ClassBox` as a box should skip it.
  - **`quality::Metrics` gains columns and becomes `#[non_exhaustive]`:**
    the phase-B yardsticks (`end_tilt` … `x_drawn`), `end_kink` and `ink_out` are new
    fields, so a struct literal of it no longer compiles outside the crate
    (it already broke with the first new field). It is what
    `quality::measure` returns: read its fields, or start from
    `Metrics::default()` and assign them. New columns no longer break it.

### Fixed

- **Deeply nested advance JSON no longer crashes the process** (#77, #78,
  contributed by arifintahu). The JSON reader recursed once per array or
  object level with no limit, so about 40 KB of nested brackets overflowed
  the stack and aborted the process (in wasm the module traps); a stack
  overflow cannot be caught, so any host feeding untrusted JSON to the
  advance renderer could be crashed. Nesting deeper than 128 levels now
  returns `advance error — JSON nested too deeply (more than 128 levels)`,
  in line with the mermaid parser (500 levels) and the advance text DSL
  (16).

- **Edge ends touch every shape's outline** (report M6, P0 #9). The edge
  stages met a parallelogram, a trapezoid (drawn as one), a hexagon and a
  cylinder as their bounding box, so ends floated 7–10 px beside a
  slanted flank or a hexagon's point and up to 4–9 px beside a drum's
  shoulder; a self-loop's ends sat on the box side of any shape, a
  diamond's included. A final stage now puts every end on the outline as
  painted, along its stroke's final run (a run leaving at more than 60°
  to its side goes straight in from it instead; an end on a drum's
  shoulder goes to the shoulder's nearest point), in `scene()`, `route()`
  and every `route_partial()` drag frame, so hosts painting the scene's
  geometry get it too. Ends spread over a hexagon's or a parallelogram's
  top or bottom keep to its straight run, off the slants, and a hexagon's
  point spreads its ends like a diamond's corner. `Scene::node_at` /
  `hit_test` now pick hexagons, parallelograms, cylinders, stadiums and
  rounded boxes by the outline those ends sit on (their empty box
  corners are no longer the node); plain boxes still pick by their box.
  Architecture service cards, picked as rounded boxes, are painted with
  the same 9 px corner (it was 8 px).
  `quality::Metrics::end_gaps` counts self-loop ends too. The advance
  writer is unchanged.
- **A `%%{ … }%%` directive written over several lines parses.** Its inner
  lines were read as diagram statements — `%%{\n  init: {\n    "theme":
  "dark"\n  }\n}%%` failed every diagram type with "expected a node id".
  The lines are now blanked before parsing (line numbers stay true), as the
  frontmatter block is.
- **Spacing an edge's end never slides its path into a node.** When the
  ports stage moved the end of an orthogonal path along its side, the
  straight leg out of that end slid with it — a long leg the router ran a
  dozen px past a box landed in it (a forward edge in `route()` drew up
  through the box beside two lanes' legs). A side whose re-spacing would do
  that keeps its ends where the router put them.
- **A nested subgraph keeps its nodes when the outer block mentions them
  again.** In `subgraph Platform … subgraph Workers … end … W1 --> Users
  … end`, the mention of `W1` after `Workers` closed moved it back into
  `Platform`; `Workers` was left empty and was not drawn at all (the
  advanced showcase drew 2 frames for its 3 subgraphs). As in mermaid, the
  first block to close keeps a node: a later mention, in the enclosing
  block or in a sibling opened afterwards, leaves it where it is. A block
  that is still open (an enclosing one) still gives a node up to the
  nested block mentioning it, and a top-level node still joins the first
  block that mentions it.
- **An edge into (or out of) a subgraph ranks it even when a cycle runs
  through the box.** `A --> box` lays the box out after `A` by standing
  for the box's entry members — those without an in-edge from inside it.
  A cycle inside the box (`Cache --> Gate` in the advanced showcase's
  Platform) left every member an internal in-edge, so the edge shaped no
  rank at all: the CI box sat beside Platform instead of above it, and
  `Reg --> Platform` ran sideways into Platform's flank. The edges that
  close such a cycle are now set aside (a depth-first walk over the box's
  own edges, in declaration order), so `Gate` enters Platform, CI stacks
  above it and `Reg --> Platform` drops straight onto its top. An edge
  meeting a box against the flow (`Rollback --> Platform` from below) now
  runs straight across the gap into the facing side instead of bending
  towards the box's entry member at its far side.
- **An edge from a member to its own box leads to the box's entry
  member.** `Dev --> CI` with `Dev` inside `CI` was ranked as an edge to
  `Build` (CI's entry member) but drawn as a short arrow up to CI's top
  border, beside the title and against the flow, leaving an empty band
  where the ranked edge ran. It is now drawn — and routed, labelled and
  picked — as that edge, from `Dev` onto `Build`, in `scene`, `route` and
  drag frames (`route_partial`, which redraws it when the entry member
  moves) alike; the scene edge keeps its ids (`Dev` → `CI`) and its index.
  The entry member is the box's first member nothing inside the box leads
  to, other than the node and anything it already links to; without one
  (or for a box drawn to its own member) the stub to the frame stays. A
  box drawn to its own member no longer ranks the member below the box's
  exit members through a stand-in nobody saw.
- **The canvas fits the drawing, with even margins.** The canvas was
  bounded by each edge's bezier control points, which reach far past the
  curve of a back-edge's bow: the demo had 65 px of empty canvas right of
  its loop against 27 px on the left (now 28 px on both sides, 383 ->
  346 px wide), back-edge's canvas was 351 px wide (now 315), stress's
  251 (now 221), and state, lr, wide-labels, bench-75 and advanced were
  padded the same way. The canvas (`to_svg`'s
  view box, a scene's `width` / `height`, the quality yardstick's) is now
  the drawing itself — each curve to its exact extremes, every stroke's
  width and end glyph, every label — and the same 28 px margin on every
  side: a static scene is shifted and sized to fit it exactly (room the
  layout left before the drawing is dropped too: dense-td's scene had
  315 px of it on the left), and `route` / `route_sized` / drag frames
  size their canvas the same way (their node positions stay the host's).
- **`scene()` of an LR / RL flowchart with wide edge labels has the
  SVG's geometry.** The layout laid an edge label's width across the flow
  in every direction, so in LR it inflated the scene's height: wide-labels
  reported a 624 px tall scene for a 413 px SVG (now 345 px, both), every
  node 119 px lower than drawn, so a host painting the `Scene` saw a
  different picture than the SVG. A label's width now runs along the flow
  in LR / RL, and a static scene's node centres are exactly where the SVG
  draws them.
- **Nothing drawn is cut off at the canvas edge.** The canvas (`to_svg`'s
  view box, a laid-out scene's `width` / `height`, the quality yardstick's
  `width` / `height`) was the bounds of the nodes, frames, labels and each
  edge's bezier points, so a route the router took round the outermost
  node or frame could run off it (a detour leg past the last column,
  clipped by up to 34 px), and so could a stroke's width or an end glyph
  at the edge of the drawing. It now covers every drawn edge — the routed
  spline to its exact extremes, half the stroke width out, and each end
  glyph's box — in the static scene, `route` / `route_sized` and drag
  frames (`route_partial`) alike, the padding round it as before. A
  static scene whose drawing reached into its 28 px gutter is shifted
  right/down so it starts 28 px in, exactly where the SVG puts it (only a
  translation after every stage: no route moves). New
  `quality::Metrics::ink_out` counts edges with ink off the canvas, gated
  at 0.
- **A twin's label in a `<<choice>>` fan finds a spot beside its line**
  when its row is crossed by its twin's steeper line: it may now step
  beside its line anywhere along the line's far half, so it is stacked
  `FAN_SIBLING_GAP` clear of its siblings instead of being left to the
  general placer.
- **Class names with hyphens or backticks parse, as in mermaid.** A
  hyphenated name used in a relation or a `note for` (`Animal-Name --> Dog`,
  `A-B --> C-D`, `A- --> B`) was a parse error, though `class Animal-Name`
  already declared it; `--` and `..` stay operators, scanned from the left,
  so `A--B` still links `A` to `B`. Backtick names (`` class `Foo Bar` ``,
  `` `Foo Bar` --> Baz ``, `` note for `Foo Bar` "x" ``) were parse errors
  or kept their backticks in the class name; the text between the backticks
  is now the class, and a colon, quote or operator inside it is part of
  the name. A marker letter glued to a name no longer hides the operator:
  `A--oC` links `A` to `oC` (it was a parse error) and `my_o--B` links
  `my_o` (it was the class `my_` aggregating `B`), as mermaid reads them.
- **Routing never returns NaN for odd node sizes.** `scene::route_sized`
  (and `scene_sized`, `box_edge_bezier`, and so `er::route` / `class::route`)
  wrote NaN bezier points and label spots when a host passed a 0 × 0 size:
  a zero-size diamond divided 0 by 0 on the way to its border. Host sizes
  now have documented semantics: a negative or non-finite (NaN, infinite)
  width or height counts as 0, and a 0 × 0 box is a point node whose edges
  meet at its centre. For finite centres — coincident ones included — every
  bezier point, waypoint and label spot is finite and the SVG writes no
  `NaN`/`inf`. Valid sizes are used exactly as before; rendering is
  unchanged.
- **Marquee selection measures the painted stroke.** `Scene::hits_in_rect`
  tested the rectangle against a sampling of each edge's centre line, so a
  marquee covering only the stroke beside the line missed it, and on a long
  bend the samples cut up to ~2px inside the drawn curve. An edge is now
  selected once its painted stroke (the curve `to_svg` draws, widened by
  half its stroke width) touches the rectangle, as `edge_at` measures it;
  a full-canvas marquee is also about 4x faster on large diagrams.
- **ER and class edges are picked at the width they are painted.** Picking
  assumed the flowchart's 1.7px stroke for every scene, while the class
  painter strokes relationships 1.6px and note links 1.2px wide. The width
  each ER/class edge is painted with now travels on the scene edge and is
  read by the painter and by `edge_at` / `hits_in_rect` alike.
- **Edge picking covers exactly the painted stroke.** `Scene::edge_at` (and
  so `hit_test`, also for ER and class scenes) measured to a fixed sampling
  of the drawn curve, a few points per spline span, which cuts inside a
  long gentle bend by up to 2px: a click on the painted line could miss
  it at a small tolerance, or pick a neighbour whose sampled chord, not
  whose stroke, passed there. It now measures to the curve itself, plus
  half the stroke width, so a point on a thick or `linkStyle`-widened edge
  picks it even at `tol = 0`, and where strokes overlap the topmost wins.
  A `~~~` link that a `linkStyle` makes visible is drawn, so it is now
  pickable and marquee-selectable too. Picking also got about 4x faster on
  large diagrams (no allocation per edge, far spans rejected by their
  control-point box). Rendering is unchanged.
- Rerouted class relationships used to be drawn as a straight line through
  the boxes they had been routed around, with their inheritance triangles
  collapsed to nothing. The 'contains' label sat 18.5px off its line. The
  class writer now draws the route through the shared `scene::edge_path_d`.
- **Parallel edges no longer cross where their ends converge.** Two edges
  between one pair whose ports bunch up at one end (the lean pins both to a
  box's corner, or they leave a small diamond at almost one point) head the
  other way round seen from there, so spacing that end's ports in heading
  order swapped them: the lines crossed and the router then rerouted one
  round the far node's side (in `LR`, over its top). Port spacing now keeps
  parallel edges in the order they are drawn in; only the final reorder,
  which uncrosses legs, still places them by heading.
- **`note "text" as N` no longer swallows the rest of a state diagram.** It
  used to start a block note that ran to the end of the file, so every
  later line vanished. It is now a free-standing note card named `N`.
  mermaid drops it entirely. A block note with no `end note` shows the
  lines it swallowed, so the mistake can be seen.
- **A state note's link no longer jumps on the first drag.** In a diagram
  with composite states, the static layout judged whether the link could
  elbow round from the state's facing side against the courses of edges it
  never draws (the stand-ins that lay out transitions to a composite),
  while `route` and `route_partial` used the drawn transitions only, so the
  first drag moved the link 60–80px onto another course. Both now test the
  elbow against the same courses: the drawn transitions, plus each
  transition to or from a composite as far as it is drawn, up to the
  composite's frame (so a note inside the composite keeps its elbow where
  no line crosses it). Two notes beside one state no longer
  block each other's elbow either, so both links now leave the facing side.
- **A hand-built mindmap of any depth renders.** The fan layout recursed a
  few stack frames per level, so a chain several thousand levels deep (built
  with `Mindmap::add_node`) overflowed the stack. Maps deeper than 200 levels
  now take the ring layout.
- Doc comments: `gitgraph::FONT` now says that since 0.33 it no longer
  sizes tags, which are a size smaller. `pie::slice_color` matches
  `style::accent(i)` for slices 0–7 and again for 16–23, not only for the
  first eight as its doc (and the 0.33.0 notes) said.
- **A 2-cycle no longer pulls its node off the middle of its fan** (report
  Q8). With the return edge written first (`CACHE --> SVC` before
  `SVC --> CACHE`), the pair was linked twice in Brandes-Köpf's neighbour
  lists, so the median landed on it and `lr`'s Service Layer sat level with
  Redis Cache instead of centred on Database / Redis. A 2-cycle now counts
  once whichever edge comes first, so either order draws the same
  symmetric fans. Parallel forward edges still count once each: a twin
  pair runs straight down its own column, as its curves are drawn for.

## [0.33.0] - 2026-10-31

Advance mode's edge router was rewritten over three phases. Together they
make "no line through a box" a property of the search rather than a case
to detect, and take crossings on the measured scenarios from seven to
zero. ER, sequence, gitGraph, pie, journey, timeline, sankey, mindmap and
architecture diagrams were reworked to read at least as well as mermaid's,
keeping flowmaid's interactive scene API, portable SVG and compact size.
Flowchart output is byte-identical. Minor, not patch: `AdvanceScene` and
several diagram structs gain public fields (see **Breaking** under Changed).
Class and state diagram work lands in a later release.

### Added

- **`AdvanceScene::crossings`** — how many pairs of edges cross in the
  drawing, counted from the geometry actually emitted and carried in
  `scene_to_json` as `"crossings"`. Pairs, not points: two edges that
  cross twice count once.
- **Terminals addressed by id.** An edge end may name a node, a named
  anchor (`a@out`), a sub-element (`a.cpu`), or both (`a.cpu@pin1`), in
  the text DSL and in JSON. Sub-elements are first-class: they have ids,
  rects, anchors, and can be edge endpoints.
- **Contrast helpers in `style`** so hosts can match the SVG writers:
  `relative_luminance`, `contrast_ratio`, `text_on(fill)` (white where it
  reaches WCAG AA 4.5:1, else the new `DARK_INK`), `MIN_TEXT_CONTRAST`,
  `ACCENT_INKS` / `accent_ink(i)` (each accent darkened just enough to
  read as text on white), a sixteen-colour `accent_wide(i)` cycle
  (`ACCENTS` then the new `ACCENTS_DEEP`) for diagrams with more than
  eight items, and a `NOTE_STYLE` card colour outside the accent palette.
  `ACCENTS` and `accent()` are unchanged.
- **ER attribute comments are drawn**, in a fourth column (type | name |
  keys | comment, the comment muted and italic), instead of being silently
  dropped: the comparison fixture lost all 33. A comment wider than
  `er::COMMENT_MAX_W` (280px) is cut with an ellipsis and keeps its whole
  text as the row's tooltip (`<title>`). For GUI painters, `er::ErRow` gains
  `comment` / `comment_full`, and `er::ErTable` gains `title`, `name_col_w`,
  `keys_col_w` and `comment_col_w` plus `name_x()`, `keys_end_x(w)` and
  `comment_x()`, so they lay rows out exactly as the SVG does. A table
  without comments keeps its keys against the right border, as before.
- **ER `direction TB|BT|LR|RL`**, previously a parse error (`unknown
  relationship operator near: 'TB'`): new field `model::ErDiagram::direction`.
- **ER entity aliases.** `p[Person]` and `c["Customer Account"]` work on a
  declaration or a block opening, as in mermaid, and flowmaid also accepts
  them in a relationship. The header shows the alias while `SceneNode.id` /
  `ErTable.name` stay the entity name. New: `model::Entity::alias` and
  `Entity::title()`. As in mermaid, the first alias given sticks.
- **More of mermaid's ER syntax parses:** `"quoted entity names"`; a block
  on one line (`A { int id PK "key" string name }`, `B {}`); several
  attributes on one line; key lists in any case (`pk, fk`); the spelled-out
  cardinalities and line types (`only one to zero or more`, `one or more
  optionally to one`, `1+`, `0+`, `many(0)`, `many(1)`, `.-`, `-.`); and any
  cardinality symbol on either side of the line.
- **`er::end_glyphs(edge, cards)`** returns the crow's feet `to_svg` draws for
  a relationship, laid along its drawn curve (rerouted relationships
  included), so GUI painters match the SVG.
- **`model::Edge::end_room`**: how much line, at each end, glyphs drawn
  outside the flowchart writer take. The layout spaces two adjacent layers
  so both glyphs and the label fit between them. Non-breaking: `Edge` is
  `#[non_exhaustive]`. Flowcharts leave it at zero, and their output is
  byte-identical.
- **Sequence participants are repeated below the lifelines**, as in mermaid
  (`mirrorActors`, on by default). Each lifeline ends on its footer box. Turn
  it off with frontmatter `config: sequence: mirrorActors: false`. New:
  `seq::SeqScene::footer` (index-aligned with `boxes`) and
  `model::SequenceDiagram::mirror_actors`.
- **Sequence actors are UML stick figures** with their name below, at the top
  and at the bottom. Before, an actor was a pale outlined box shaped like a
  participant. GUI painters get the same geometry from
  `seq::actor_figure(&PartBox)`, which returns a `seq::ActorFigure`. An actor's
  `PartBox` is the slot for the figure and its name, `seq::ACTOR_H` (48px)
  tall. Participant boxes stay `BOX_H` and are top-aligned with it.
- **Scoped sequence frames, as an option.** With frontmatter
  `config: sequence: scopedFrames: true`, each `loop` / `opt` / `alt` / `par`
  frame spans only the lifelines and notes it covers, as in mermaid. This is a
  flowmaid key, and mermaid ignores it. Aligned full-width bands stay the
  default. New: `model::SequenceDiagram::scoped_frames`.
- **More of mermaid's gitGraph syntax parses:** the documented header forms
  `gitGraph TB:` / `gitGraph LR:` / `gitGraph BT:` and a bare `gitGraph:`
  (previously "unknown gitGraph orientation: 'TB:'"); `branch name order: n`;
  `merge name type: NORMAL|REVERSE|HIGHLIGHT`; quoted branch references
  (`branch "my topic"`, `checkout "my topic"`, `merge "my topic" id: "m"`);
  and commit messages (`commit msg: "…"` or `commit "…"`), read and not drawn,
  as in mermaid.
- **`gitgraph::REVERSE_MARK`**: the label a REVERSE commit's scene node
  carries, so a host that draws node labels shows the commit crossed out.
- **`accTitle` / `accDescr` in pie, journey and timeline** now become the
  SVG's accessible name and `<desc>` (they were parsed and dropped, and the
  name was always "Pie chart" / "User journey" / "Timeline"). Without an
  `accTitle` the diagram's own `title` is the accessible name. New fields:
  `PieChart`, `Journey` and `Timeline` `::acc_title` / `::acc_descr`.
- **Pie labels down to 1%, as in mermaid** (slices under 4% used to get
  none). A label sits inside its wedge when its text box fits there, tested
  against both radial edges and the rim; a slice too thin for that gets its
  label just outside the rim on a short leader line, and neighbouring
  outside labels are pushed apart, away from the pie. The label geometry is
  in the scene for hosts: `PieScene::labels` (`pie::PieLabel`: text,
  anchor, inside/outside, leader). New: `pie::slice_color`,
  `pie::LABEL_R_MAX`, `pie::SEPARATOR_W`, `pie::LEADER_OUT`,
  `pie::OUTSIDE_ROW_H`.
- **Journey faces trace the satisfaction curve.** Each face (with its dots
  and label) sits `journey::SCORE_STEP` lower per point below 5, so the path
  linking the faces rises and falls with the score instead of being a flat
  line. Actor dots and faces carry native tooltips (`<title>Me</title>`,
  `<title>Make tea: 5</title>`). New: `TaskGlyph::{label, actor_ids,
  exact_score}`, `journey::{section_color, actor_color, SECTION_FILLS,
  SECTION_GAP, SCORE_STEP, LABEL_WRAP_W}`.
- **Journey scores like `3.5` or `-1` parse**, as mermaid's `Number()` reads
  them (they were a parse error). The score is clamped to 1..=5; `3.5` sits
  halfway between 3 and 4. New: `JourneyTask::exact_score` (`score` stays
  the rounded whole step).
- **Long journey task names and timeline periods/events wrap** (at 150px and
  160px) instead of widening their column without bound. New:
  `timeline::WRAP_W`, `PeriodGlyph::line_segments`.
- **Sankey `nodeColors` and `labelStyle`** (mermaid 12 config). A
  `config.sankey.nodeColors` map (block or `{ … }` flow form, quoted
  labels allowed) paints the named nodes in that colour verbatim (escaped),
  and the palette keeps the nodes around it clear of that colour — hex, CSS
  named colours (`steelblue`) and `rgb()` alike;
  `labelStyle: outlined` draws every label over a white halo and, as in
  mermaid, hangs labels left of the busiest column on their node's left.
  New: `SankeyConfig::{node_colors, label_style}`, `model::SankeyLabelStyle`,
  `SankeyNodeGlyph::{custom_color, label_text, label_lines, fill()}`,
  `SankeyScene::label_style`, `sankey::LABEL_H`.
- **Mindmap `::icon(…)` and `:::class` lines are kept** (they were
  dropped silently). An icon draws as a small built-in line glyph left of
  the label (book, file, code, cog, user, home, star, heart, check, bolt,
  cloud, database, globe, search, mail, lock — matched by name, so
  `fa fa-book`, `mdi mdi-cog` work; anything else gets a neutral sparkle),
  with the icon name as its tooltip; no icon font is needed. Classes go
  into the SVG as a `class` attribute, as in mermaid, so page CSS can style
  the node, and — a flowmaid extension — `classDef name fill:…,stroke:…,
  stroke-width:…,color:…` lines in the mindmap colour the nodes carrying
  that class (text still picks a readable ink when only `fill` is given,
  whether it is hex, a CSS colour name or `rgb()`).
  New: `MindNode::{icon, classes, style}`, `MindNodeBox::{font_size,
  font_weight, icon, classes, style, paint(), ink()}`,
  `mindmap::{icon_strokes, label_centre, underline, ICON}`.
- **More of mermaid's architecture-beta syntax parses.** `junction id` /
  `junction id in group` (a bare point where edges meet, drawn as a dot);
  the `{group}` edge modifier (`a{group}:R --> L:b{group}`), which attaches
  that end to the service's group frame, as in mermaid; labelled edges
  (`a:R -[calls]-> L:b`, drawn with flowmaid's white label chip); optional
  `[title]`s (`service db(database)`), quoted titles (`["Edge, west"]`);
  iconify-style icon names (`mdi:database`); and `align row|column …` lines,
  accepted and not applied. All of these used to be parse errors.
- **`accTitle` / `accDescr` are drawn for architecture diagrams**: the title
  replaces the SVG's `<title>` / `aria-label`, the description becomes a
  `<desc>`. New fields `Architecture::{acc_title, acc_descr}`.
- New model fields: `ArchService::junction`, `ArchEdge::{from_group,
  to_group, title}`.
- `ArchScene::title_at`: where each group title is drawn (left end and centre
  line), index-parallel with `scene.clusters`, so a host paints titles where
  the routes avoid them.
- **Constructors for the model structs that became `#[non_exhaustive]`**, so
  downstream code can still build diagrams by hand (see **Breaking** under
  Changed):
  - `Mindmap::add_node(parent, text, shape)` fills in `depth`, `branch` and
    the parent's `children` the way the parser does, which now uses it too.
  - `JourneyTask::new(name, score, actors)` clamps and rounds the score
    exactly as the parser does (which now uses it too). A NaN counts as 3.
  - `ArchService::new(id, title)` and
    `ArchEdge::new(from, from_side, to, to_side)`.

  `tests/model_build.rs` builds each of these models from outside the crate
  and checks that it renders byte-identically to the source it mirrors.

### Changed

- **Every edge is routed on a channel grid** built from the layout, with
  A\* paying length, bends and conflicts, replacing eight hand-tuned
  routers. Edge paths change; node and lane geometry does not.
- **Crossings are negotiated away** rather than accepted: each pass lifts
  the edges involved in a crossing back out of the lattice and routes
  them against all the others while the price of a crossing escalates.
- The canvas now grows to contain routes that leave the lanes.
- **ER diagrams flow top to bottom by default, as in mermaid.** The flow was
  hard-coded left to right, which stacked every unconnected table in one
  tall column: the comparison fixture went from a 602×950 portrait with an
  empty right two-thirds to a landscape layout arranged like mermaid's.
  `direction LR` restores the old flow.
- **Crow's feet are easier to read.** They follow the drawn curve, with each
  bar square to the stroke where it crosses it. Along the line they are
  longer (bars 6px apart, a 15px fork, a r=5 circle), but they stay 12px
  across, so the glyphs of two relationships on neighbouring ports never
  merge. They are now painted over the tables, so the border no longer
  covers prong tips that end on it.
- **A relationship that closes a cycle is drawn as a plain line.** It used to
  be laid out as a flowchart back-edge bow, which came in nearly along the
  border and crushed its crow's foot. Each scene edge still runs from its
  relationship's `from` entity to its `to` entity.
- **Entity headers:** the accent band is square where it meets the body (no
  more white notches at the join), and the table outline is drawn on top of
  it.
- **Sequence messages meet activation bars at the bar's edge.** Heads used to
  run 4px into the bar, and lines started from its middle. With nested bars, a
  message on the left meets the outer bar and a message on the right meets the
  innermost one. A self-message loops out from the bar's right edge.
- **Sequence notes are a pale yellow card** (`style::NOTE_STYLE`), as in
  mermaid. They used to be the same amber as the third participant's header
  and activation bars, so a note looked like it belonged to that participant.
- **Frame conditions line up.** An `else` / `and` condition now sits in the
  same left-aligned column as the frame's first condition, next to the chip,
  with the same spacing. It used to be centred. Each condition label has a
  white card behind it, so lifelines no longer run through the text.
  Dividers are drawn as heavy as the frame border (1.2px). Activation bars are
  painted over the dividers and over the label cards and keyword chips, and the
  label text is painted over the bars, so an open bar stays one unbroken bar
  where it passes under a frame or `else` / `and` label.
- **Tighter column spacing next to a self-message.** A self-message's label
  used to keep half of the next participant's header box clear, even though
  that box is not on the message's row. It now only clears the next lifeline,
  allowing for an activation bar there, so that gap is no longer much wider
  than the others.
- **gitGraph looks like a git graph, not a draft.** Every line is drawn in
  the colour of the lane it runs along, 5px wide with round caps (it was a
  2px navy thread for every edge). Forks and merges are rounded elbows, as in
  mermaid: a fork drops straight from its parent and runs along the new
  branch, and a merge runs along its branch and climbs straight into the merge
  commit. The old curves hugged the source lane and arrived on a 38-72° slant.
  When a commit sits on the stretch the elbow would run along (main merged
  into a branch that has committed since), the elbow takes the other lane
  instead of running through that commit. Two legs that leave one commit on
  the same side run side by side instead of on top of each other, so a merge
  in and a fork out of the same commit stay distinct.
- **Commit glyphs:** a merge commit is a ring around a light core, REVERSE a
  filled disc crossed out with an X, HIGHLIGHT a square outlined in ink. As in
  mermaid, the commit type decides the glyph before merge-ness does. For
  generic `Scene` painters the glyph is the node shape: `DoubleCircle` for a
  merge, a square `Rect` for HIGHLIGHT, and a `Circle` labelled
  `REVERSE_MARK` for REVERSE.
- **Labels never sit on a line.** A commit id or tag that its own commit's leg
  would cross steps aside of it, and ids are drawn over a white halo. In LR,
  ids are measured: each column sits just far enough right that no id, tag or
  leg reaches into the one before it (`COMMIT_DX` is now the 50px minimum
  instead of a fixed 90px). Short ids pack tighter than before, and long ids
  no longer run together. In TB/BT, commit ids sit left of their commit and
  tags right of it (it used to be the other way round), and each lane sits far
  enough over to fit the ids beside it. The canvas is fitted around everything
  drawn (`PAD` 24px), so a long last id or a TB tag is never clipped.
- **Tags are luggage labels** (12px text in the lane's ink on a white pill
  with a hole). They used to be bold 13px text, styled exactly like the branch
  names. **Branch names sit on pills in the lane's colour**, with white or dark
  text, whichever reads on the pill. A dashed guide runs along every lane.
- **`GitBranch::order` is the lane rank** after `order:` options are applied
  (it was always the creation index). The renderer ranks branches by it, ties
  by index, so a hand-built graph may use any increasing numbers. Colours
  follow the lane.
- Scene edges carry their colour and width in `meta.style`, and an elbow
  carries its corner as both `bezier` control points plus a dense rounded
  `waypoints` polyline that a host's spline reproduces. Merge edges are now
  `EdgeKind::Open`: the scene said `Arrow` but the SVG never drew an
  arrowhead, and mermaid draws none. Commit dots are r=11 (was 12).
- **Pie:** radius 110 → 130, labels start at 0.72 r (was 0.62 r), so "5%"
  and "4%" in the showcase sit inside their wedges with room to spare
  instead of reading as "5%4%". Percentages round halves up like mermaid's
  `toFixed(0)` (1:7 prints 13% / 88%, not 12% / 88%). The legend is
  measured at the 13px it is drawn at (the right margin was 34px, now
  `PAD`) and the title as 16px bold; a chart narrower than its title is
  centred under it. Slices cycle sixteen colours (`style::accent_wide`), so
  a ninth slice no longer repeats the first; the first eight are unchanged.
  The white separators are drawn once per boundary, narrower next to a
  sliver, so a 0.35% slice shows as a slice rather than a seam.
- **Journey:** section bands are pale fills (each accent mixed 74% toward
  white) with the name in dark ink, and actors use their own colours, which
  skip green, amber and coral, so a band or an actor dot never reads as a
  score. Neighbouring bands keep an 8px gutter (their rounded corners used
  to notch each other). Columns widen to fit a section's bold name and a
  task's row of actor dots (12 actors overflowed). Long titles are measured
  as 17px bold, and the actor legend is truly centred (it sat ~9px left).
  Task dots and legend dots share one size (5px). A frown no longer rises
  into the eyes.
- **Timeline:** the dashed task line is drawn only in the gaps between
  events, so it never strikes through event text, and the tick is drawn
  over it (with a white ring, radius 4.5). Period labels are bold. The axis
  is darker and 2px (`timeline::AXIS_COLOR` is now `#8a90a8`, 3.2:1 on
  white; the task lines keep the pale colour as the new
  `timeline::TASK_LINE_COLOR`). Periods before the first `section` keep
  neutral ticks (`timeline::UNNAMED_COLOR`) and named sections take the
  palette from its start. A section name wider than its columns widens
  them; long titles are measured as 17px bold and the content is centred
  under them; the title keeps a `timeline::TITLE_GAP` above the first band.
- **Mindmap layout: children hang off their parent** (report B6). Every
  depth used to sit on a fixed ring round the root (`RING` 172): a sparse
  909×773 canvas with 9% ink and leaf spokes from 55 to 223px. Each child
  now sits on a spoke from its parent, and siblings are swept round it
  clockwise in source order, each taking the first direction where its
  whole subtree stays clear (boxes 10px apart, no connector through a box
  or across another). Spokes start at `mindmap::TRUNK` (46px, border to
  border) from the root and `mindmap::SPOKE` (34px) below; a fan that does
  not fit lengthens its spokes only as far as it needs (searched back down
  after the first length that fits), then each child's own spoke is
  shortened as far as it stays clear, so a leaf branch sits close in beside
  a bushy one. The root hands its spare arc out evenly round the circle, so
  no sector is left empty: on 50 test maps the widest empty wedge round the
  root is under 65° (mostly under 15°), where a shared trunk left 100–157°.
  Other fans keep within 160° of the outward direction when they fit (up to
  280° when crowded) and aim their heaviest child straight on, so a chain
  runs straight; a root's only branch goes right. A crowded root (eight or
  more branches) also tries narrow first-level fans and keeps them when that
  shortens the longest connector. The showcase is 790×443 (node boxes
  cover 25% of it) with every spoke 34–54px; maps of 30–200 nodes need half
  the ring layout's canvas area or less. Boxes never overlap, connectors
  never cross and none runs through a box. The search has a work budget
  that grows with the map — random maps of 25–220 nodes and three to five
  levels lay out in 1–140 ms using at most 36% of theirs — so only a map
  that needs more (a full 511-node binary tree; a few thousand nodes
  against the cap of about a second's work) or that has more than 120
  branches on the root falls back to the ring layout, which is sparse but
  now just as clean (see Fixed). `route()` (drag) is unchanged.
- **Mindmap shapes.** `((circle))` is a true circle round its label (was a
  1.6:1 ellipse) and is drawn as `<circle>`. A node without a wrapper is
  now its own shape, `MindShape::Default` — mermaid's default node: rounded
  top corners, a flat bottom with a darker underline — instead of the same
  pill as `(rounded)`; `(rounded)` is a full pill and `[square]` has sharp
  corners. The cloud is made of round overlapping lobes (it was a jagged
  polygon that read as a second explosion); the bang's spikes are one depth
  all round a stadium that holds the label (they were 4× longer at the
  sides than on top). Both are sized round their label instead of by fixed
  multipliers. New: `mindmap::{BANG_SPIKE, CLOUD_LOBE, UNDERLINE_H,
  UNDERLINE_SHADE}`.
- **Mindmap hierarchy reads at a glance.** The root is filled with a deep
  indigo ink (`mindmap::ROOT_FILL` `#2f3768`, white bold 18px label)
  instead of a pale `#c9cfe0` that receded behind its own branches;
  first-level labels are 15px semibold, the rest 14px; connectors taper
  9 → 4.5 → 2.25 → 2px (were 4.5/3.5/2.5); horizontal padding 16px (was
  12). New: `mindmap::{ROOT_FONT, BRANCH_FONT}`.
- **Sankey colours never clash with a neighbour.** Nodes used to take
  `accent(i % 8)`, so Losses was painted like Electricity (a flat green
  ribbon between them) and Homes (indigo) sat on Industry (steel blue). Each
  node now gets a colour from the sixteen-colour `style::accent_wide` cycle
  that differs (CIE76 ΔE ≥ 35) from every node it shares a ribbon with and
  from the nodes directly above and below it, preferring one no other node
  uses; a diagram without clashes keeps the plain cycle.
- **Sankey labels are measured and kept off each other and the nodes.**
  At `width: 450`, "Electricity (124 TWh)" used to print over "Industry
  (48 TWh)", and a long sink name ran across the middle column. A label now
  slides along its own node's span (half-line steps), then tries the other
  side, until it clears every other label (with room to read two labels on
  one baseline apart) and every other node. Only when no clean spot is left
  inside may a first-column label hang off the left edge or a last-column
  label off the right. The canvas keeps its configured `width` whenever it
  can: the columns first draw in from the margins (to half their span, and
  only as long as no label gets crowded), then labels that still do not fit
  or still crowd wrap at spaces onto more lines (the value kept whole,
  `SankeyNodeGlyph::label_lines`, drawn as `<tspan>`s); only what is left
  over widens the canvas at that edge. Labels between columns cannot hang
  anywhere, so while one still prints on another label or a node (long
  names at a narrow `width`), the columns spread apart in steps of 1.2×,
  the long names still wrapped at the configured width's share, so the
  canvas grows only as far as that needs. A four-column, 17-node diagram
  at `width: 350` comes out 491px wide with every label clear; on 40
  random diagrams of three to five columns with long names at widths
  250–600, every label is clear. Stacked nodes too thin for a line of text
  get a wider gap. Labels are drawn at mermaid's 14px (was 13) and after
  all nodes.
- **Sankey crossings: a backward sweep.** The barycentre ordering only ever
  swept left to right, so the first column kept declaration order and the
  showcase kept one avoidable crossing (Coal→Electricity over Gas→Heating).
  Forward and backward sweeps now alternate and the ordering with the fewest
  crossings is kept — the first forward sweep's unless a later one strictly
  beats it, so the extra sweeps never add a crossing. The showcase now has
  none.
- **Sankey ribbons stack by position.** A ribbon that skips a column was
  stacked by comparing column ranks across different columns; ribbons now
  leave a node in the vertical order of their targets and enter it in the
  order of their sources.
- **architecture-beta lays services out by their ports, like mermaid.**
  `a:R -- L:b` puts `b` right of `a`, `a:B -- T:b` below it, a mixed pair
  such as `a:R -- T:b` diagonally; services feeding one port stack in a
  column in declaration order. Groups stay contiguous: no frame overlaps
  another or covers a service that is not its own. Unconnected groups and
  services are packed in rows of about √n instead of one long strip. On the
  comparison diagram Redis now sits right under Business Logic, Web and Mobile
  share a column, and the canvas is 882×488 (1.8:1) instead of a 1276×192
  strip (6.6:1). The old grid followed declaration order and ignored ports.
- **Edges leave and enter along their port normals and are routed around
  every service box, junction and group title**, orthogonally with rounded
  corners. Edges that share a port merge into one trunk in the gap between
  frames; other edges pay to cross each other, and an edge never turns on,
  runs along (or a hair beside) or passes through the stub of an unrelated
  edge, or runs through a junction's dot — each would draw a junction that is
  not there. Routes keep off frame outlines, and a few outer channels give
  edges going round the drawing room to stay apart. Edges are drawn after the
  boxes, so nothing can hide under a fill. Scene edges carry the routed path
  as densely sampled, corner-rounded `waypoints`, so a host splining through
  them (and `Scene::hit_test` / `edge_at`) follows the drawn line.
- **Service boxes:** labels are 14px (was 13px) and wrap inside the 150px box
  instead of overflowing it, over balanced lines; a single word too long to
  break widens its box. Icons are 24px (was 16px), and icon plus label are one
  block centred in the box (it sat 8px high, and the label 2px left of centre
  because of a trailing newline). Boxes take the accent colour of their
  top-level group instead of one colour per declaration index. Two services an
  edge joins sit 56px apart (was 28px for all siblings), so arrows keep a shaft.
- **Icons:** every glyph whose default presentation is text (☁ ✉ ⚙ 🗄 🖥 🛢)
  carries VARIATION SELECTOR-16, so all icons render in colour (some were drawn
  monochrome). `database` is an oil drum (was a file cabinet), `server` the
  rack-like cabinet (was a desktop monitor), `cpu` a gear (was a brain); new
  names: `desktop`, `firewall`, `container`/`docker`/`package`,
  `settings`/`config`/`gear`, `monitoring`/`metrics`, `log`/`logs`,
  `alert`/`bell`/`notification`, `api`/`plug`.
- flowmaid's own named qualifier `a{g}:R` now means the same as `{group}`
  (the edge attaches to group `g`'s frame) and still checks that `a` is in `g`.
- **Group titles move off an edge that rises through them.** When an edge
  enters (or leaves) the top port of a service right under its group's title,
  the title starts just right of the edge's line and the frame widens to hold
  it, so the edge runs straight instead of striking the title or wiggling
  round it. Titles are measured wide (bold text, colour emoji at 1.3em) and
  edges keep 8px from either end.
- Groups linked to several other groups keep their own grid: each group is laid
  out by its own edges from one anchor, and another group's services no longer
  push its cells around (they used to come out tangled in larger diagrams).
  Two boxes that face each other with a port each keep an edge's gap even when
  no edge joins them, so their stubs never meet and read as a link.
- Routing large architecture diagrams is much faster: the lattice is built per
  clearance instead of per point × clearance, and once a diagram's searches have
  done a lot of work, later ones weight their estimate. A 200-service random
  tangle takes ~1.4 s instead of ~20 s, a 120-service grid ~4 ms instead of
  ~60 ms; ordinary diagrams route exactly as before the budget.
- **Breaking** (needs a **minor** bump). Nothing public is removed or
  renamed, and every function keeps its signature. What breaks, and how to
  migrate:
  - **Model structs gain fields and become `#[non_exhaustive]`:**
    `model::Entity`, `PieChart`, `Journey`, `JourneyTask`, `Timeline`,
    `MindNode`, `Architecture`, `ArchService`, `ArchEdge` and
    `SankeyConfig`. Outside the crate a struct literal (with or without
    `..Default::default()`) and a pattern without `..` no longer compile.
    Start from `Default` and assign the fields for `PieChart`, `Journey`,
    `Timeline`, `Architecture` and `SankeyConfig`; get an `Entity` from
    `ErDiagram::ensure_entity`; use the new constructors for the rest:
    `Mindmap::add_node`, `JourneyTask::new`, `ArchService::new` and
    `ArchEdge::new` (see Added). `ErDiagram` (new field `direction`) and
    `SequenceDiagram` (new fields `mirror_actors`, `scoped_frames`) gain
    fields too, but they already had a private field, so this changes
    nothing for them. `Edge::end_room` is non-breaking because `Edge` was
    already `#[non_exhaustive]`.
  - **Scene structs gain fields and become `#[non_exhaustive]`:**
    `er::ErRow`, `er::ErTable`, `seq::SeqScene`, `pie::PieScene`,
    `journey::TaskGlyph`, `timeline::PeriodGlyph`, `sankey::SankeyNodeGlyph`,
    `sankey::SankeyScene`, `mindmap::MindNodeBox` and
    `architecture::ArchScene`. They come from each module's `scene()` (or
    `route()`). Reading and assigning their fields still works. To change
    one, clone it and assign: struct update syntax
    (`ArchScene { scene, ..old }`) is refused for these types.
    `SeqScene::default()` still exists.
  - **`MindShape`** gains a `Default` variant and becomes
    `#[non_exhaustive]`, so a `match` needs a `_` arm. `Default` is now
    `MindShape::default()`, and the parser gives it to a node without a
    wrapper (it used to give `Rounded`), so code that tested for
    `Rounded` to find such nodes should test for `Default`. `Rounded`
    (`id(text)`) still draws a pill.
  - **Defaults of hand-built models now match the parser.**
    `SequenceDiagram::default()` has `mirror_actors: true`, so a hand-built
    diagram gains the footer row of participant boxes; set it to `false`
    to drop that row. `ErDiagram::default()` now flows top to bottom
    (`direction` is `Direction::TD`) where ER used to be hard-coded left to
    right; set `direction = Direction::LR` for the old flow.
  - **Scene semantics:** in a gitGraph scene, merge edges are
    `EdgeKind::Open` (they were `Arrow`), and every edge carries its lane
    colour and width in `meta.style`. Commit nodes used to all be `Circle`.
    Now a merge is a `DoubleCircle`, a HIGHLIGHT commit a square `Rect`, and
    a REVERSE commit a `Circle` labelled `REVERSE_MARK`. The renderer now
    ranks lanes by `GitBranch::order` (see Changed). Pie slice `i` takes
    `pie::slice_color(i)`, which is `accent(i)` only for the first eight
    slices.
  - **Public constants with a new value or meaning.** They still compile,
    but code that lays things out from them gets new numbers. Each one whose
    meaning changed says what it was in 0.32 in its doc comment:
    - `architecture`: `CHILD_GAP_X` / `CHILD_GAP_Y` are 32 (were 28) and
      now only separate children that no edge joins. Two children an edge
      joins sit at least 56px apart. `GROUP_GAP` (50) now separates a group's frame
      from any sibling, nested groups included, where it used to apply
      only between top-level groups. `SERVICE_W` × `SERVICE_H`
      (150 × 70) is now the smallest box, not the fixed size. `FONT` is
      14 (was 13) and `ICON_FONT` is 24 (was 16).
    - `gitgraph`: `PAD` is 24 (was 30), the margin round the drawn
      content. `COMMIT_DX` is 50 (was 90) and is now the minimum column
      pitch: LR columns move right as their labels need. `BRANCH_DY` (70)
      is now the minimum lane pitch in TB/BT. `BRANCH_LABEL_W` (70) is now
      the minimum width of the LR name column, and TB/BT no longer
      reserve it. `R` is 11 (was 12).
    - `journey`: `DOT_R` is 5 (was 4) and now sizes the legend dots too.
      `DOTS_H` is 20 (was 16).
    - `mindmap`: `PAD_X` is 16 (was 12) and `PAD_Y` is 8 (was 7). `RING`
      (172) is now only the least ring spacing of the fallback layout.
      `FONT` (14) no longer applies to the root or the first level, which
      use `ROOT_FONT` and `BRANCH_FONT`.
    - `pie`: `RADIUS` is 130 (was 110). `LABEL_R` is 0.72 (was 0.62) and
      is now where a label starts: it may slide out to `LABEL_R_MAX`, or
      outside the rim. `MIN_LABEL_FRAC` is 0.01 (was 0.04).
    - `sankey`: `FONT` is 14 (was 13).
    - `timeline`: `AXIS_COLOR` is `#8a90a8` (was `#c2c8dc`) and now
      colours only the axis. The task lines keep the old colour as
      `TASK_LINE_COLOR`. `TICK_R` is 4.5 (was 3).

### Fixed

- A loop from a node back to itself between opposite sides drew a line
  straight across the node instead of a loop.
- An edge from a node to itself discarded any anchor or sub-element it
  named, because the loop was chosen before the terminals were resolved.
- Parallel edges were drawn on top of each other, and five or more
  parallel ported edges could be drawn through the node between them.
- A route could step out and come straight back along the same line.
- **Low-contrast white text on accent fills.** Class and ER headers,
  sequence participant boxes, journey and timeline section bands, pie
  percentages and mindmap branches wrote white on every accent, below
  WCAG AA on six of the eight (amber 2.6:1, green 3.2:1, rose 4.1:1).
  The text now takes white or a navy near-black by contrast with its
  fill, so every label reaches 4.5:1; indigo and violet keep white.
  Gitgraph lane names and tags, and sequence actor names, written in the
  raw accent on white, use the accent darkened as needed. Only text
  colours change: no geometry, and flowchart output is byte-identical.
- **ER relationship labels no longer cover the crow's feet.** The label pill
  sat on the line's midpoint and was painted last. On the fixture it hid the
  zero circle, so `o{` read as `|{`; on a line widened only enough for its
  label, it hid both ends. A label now sits in the stretch the glyphs leave
  free, or beside the line when there is none, and the layout reserves that
  stretch.
- **Rerouted ER relationships follow their route.** A relationship rerouted
  around a table used to be drawn as its straight chord, through the boxes,
  with zero-size glyphs.
- **An explicit `activate` / `deactivate` bar starts and ends at its
  message**, as the `+` / `-` shorthand always did. It used to start and end
  14px late, one partial row after the message it belongs to.
- **Sequence frames contain their notes.** A `Note right of` the last
  participant, or `left of` the first, inside an `alt` / `opt` / `loop` hung
  half outside the frame, and the border cut through it. Frames (and nested
  frames, inset) now widen together to contain their notes, self-message labels
  and condition labels.
- **A headless dashed message reaches its lifeline.** The dash pattern now
  ends with ink at both ends (`stroke-dashoffset`). Before, a `-->` could stop
  in a 4px gap short of its target.
- **A REVERSE commit no longer reads as a merge.** It was drawn as a white
  hollow ring, which is mermaid's merge marker (report P0 #15).
- **Merge curves no longer strike commit ids.** "merge-hotfix" was crossed out
  mid-word on the comparison fixture.
- **`branch dev order: 2`** created a branch literally named "dev order: 2".
- **`merge x type: HIGHLIGHT`** parsed, but the type was dropped.
- **TB/BT tags on the first lane** hung off the left edge of the canvas, and
  LR tags sat about 2px from its top.
- **A branch name longer than about 9 characters** ran into the first commit
  column. The name column now widens to fit the name.
- **The mindmap ring layout no longer overlaps boxes or runs connectors
  through them.** It put depth `k` on a ring `k · RING` (172px) out and
  spread each family over its parent's whole wedge, so big boxes on
  neighbouring rings overlapped and a connector to a child far round its
  ring cut back across others: on 60 random maps of 25–220 nodes it
  overlapped boxes on 54. Each ring now sits far enough out that its boxes
  clear the ring inside it, every box keeps to its own wedge, a family sits
  packed round its parent, and wherever a connector still bends back
  towards the root or passes through a sibling the gap out to that ring is
  widened until none does. Sparse, but clean on any tree; it is now only
  the fallback of the fan layout (see Changed).
- **architecture: an edge no longer passes behind or through a service box**
  (report P0 #12). On the comparison diagram `web -- api` ran behind Mobile
  App, so it read Web–Mobile–API, and `svc -- cache` ran through PostgreSQL,
  so Redis looked unconnected. Reordering the source drew a different false
  link.
- **architecture: services outside every group** were all drawn on top of
  each other at the canvas origin; they are laid out like any other service.
- architecture: a route over the top row (or left column) and its label chip
  could reach past the canvas edge and be cut off; the drawing now moves down
  or right to keep a margin round every route and chip.
- **architecture: edge label chips no longer cover each other, a service box,
  a junction or a group title.** Each chip is placed after every route is
  known. It slides along each leg of its edge's route. It prefers a stretch
  of line its edge does not share with another edge, and keeps clear of its
  own route's bends. When no stretch has room, it sits just beside its own
  line. Two labelled edges between the same two services (a request and its
  reply on one line) each get a chip's room in the layout, and their chips
  are placed together. Previously a chip went to the middle of the route's
  longest flat leg without checking anything else. On a labelled shop
  diagram, 'read replica' hid 'sql' on the trunk into Postgres and 'https'
  covered 'REST over https'. A chip wider than its leg hid the route's
  corners. Across 800 random diagrams there were 64 chip-on-chip overlaps,
  59 chips on a box and 160 chips on an unrelated edge. Now there are 0, 0
  and 13; the 13 are in dense tangles where no free spot touches the line.

## [0.32.0] - 2026-10-28

Flowchart layout and edge routing rework. Minor, not patch: almost every flowchart's SVG
output changes (ports, routes, label positions, crossing gaps, canvas size), and rendering
is slower than 0.31.1 in exchange for the quality gain.

- **Quality on a set of 13 real-world architecture flowcharts** (static | interactive
  `route()`): edges through unrelated nodes 16 | 77 -> 0 | 0; parallel overlap length
  49930 | 27954 px -> 626 | 376 px; shared ports 221 | 61 -> 0; worst aspect ratio 7.8 -> 2.8;
  layout defects counted by the new harness 425 | 373 -> 28 | 18.
- **Cost:** static `scene()+to_svg` is about 2-35x slower than 0.31.1 (largest measured:
  0.7 -> 24.6 ms native for a 41-edge diagram). The worst interactive `route()` drag frame
  is 9-10 ms native on dense diagrams; `route_partial()` stays under 6 ms. Details per
  stage are under Changed below.

### Added

- **Layout-quality metrics harness.** A hidden `flowmaid::quality` module measures a
  flowchart's static layout and its interactive `scene::route` path (fed the static centres,
  as the playground draws it): edges through unrelated nodes / frames, edge-edge crossings
  and parallel overlaps, cramped gaps, node / frame overlaps, label collisions, shared
  ports, flow-axis wiggles, wrong frame sides, largest-object centring, aspect ratio, and
  `route()` time. `examples/quality.rs` prints it as TSV for a directory of `.mmd` files
  (optionally writing both SVGs); `tests/quality.rs` gates synthetic fixtures under
  `tests/fixtures/quality/` against the 0.31.1 baseline. Not a stable API.

### Changed

- **Router round 2: channels with real separation (breaking output change).** One clearance
  block (`EDGE_SEP` 12, `NODE_SEP` 12, `FRAME_SEP` 14, `CHIP_SEP` 6 px) is shared by the
  edge stages and the quality yardstick, which re-exports it. The repair score now counts
  title chips an edge touches (as hard as a frame), and px instead of counts for runs on
  top of other edges, cramped runs within 12 px of an unrelated edge and runs along frame
  borders or node sides; a chip touch, a border ride or a cramped run over 24 px triggers a
  search for a clearer channel. Every candidate is scored against the accepted edges in
  both modes (`route()` no longer takes the first scene-clean one). The lattice keeps nodes
  12 px off and runs its frame tracks `FRAME_SEP / 2` (7.5 px) off each border, so a
  channel between two frames `FRAME_SEP` apart keeps one track down its middle; the score
  and the nudge hold the full `FRAME_SEP`. A blocked frame gets a banded ring (closed to the
  strict tries; in `route()` tagged with the frame, which is cheaper). The static scene adds
  offset tracks beside accepted legs that took a channel line; the channel detour uses the
  same separations and lanes two tracks deep, ranked against the accepted edges. A rerouted
  end on another side of its node takes the free slot nearest the side's middle instead of
  the shared midpoint. An original whose only fault is crossing a frame between its nodes
  keeps its free curve over a reroute that would ride a border 120 px longer or run cramped
  beside other edges (narrow-channel rule). In the static scene the rule also keeps an
  original whose only faults are frames or title chips over a reroute that threads a channel
  narrower than two frame separations (28 px, between two parallel frame borders or node
  sides) for more than 24 px while riding borders or running cramped longer than the
  original; such a candidate is passed over and the next try may find a clear channel. A
  labelled edge is no longer rerouted for spacing alone (a border ride under 120 px or a
  cramped run) in the static scene: on a reroute its label must be re-placed, and in the
  crowded spots the reroute leaves it, it landed on other edges' strokes and arrowheads.
- **Channel nudge over every orthogonal path, after the ports are respaced.** A new stage
  after `ports::respace` spreads the legs of orthogonal paths that share a channel, port legs
  included, 12 px apart (squeezed to 8, then 6.5 px only when the channel cannot hold them)
  inside the slab left by nodes, frame borders, chips, other legs and free curves, ordered
  so their turns do not cross. A channel too narrow for its legs at 8 px is split at a frame
  border beside it: the fewest legs on that side run past the border, a frame separation
  clear of it (into the frame when an end of theirs lies inside it, or out of the frame they
  run in), and the rest stay in the channel; `route()` then also tries the split with the
  border kept 7.5 px off (just outside a border ride). The last resort squeezes the group to
  6.5 px with nodes 8.5 px and frame borders 7.5 px off. No tier spills legs across or onto a
  frame border any more; a port leg slides its port along a straight side, in order
  and spaced from the side's other ends. The static scene also moves a leg alone in its
  channel off the borders and nodes beside it; `route()` spreads shared channels only. It
  replaces the router's old rerouted-legs-only nudge and border `unhug`. Stair steps under
  28 px are merged into one leg, and finished paths with inner corners are rounded with
  corners up to 36 px where the scene allows (one soft-orthogonal style). Every change of an
  edge is kept only when it scores no worse.
- **Ports follow the routed headings (end crossings), static scene.** After the nudge, a
  side two of whose neighbouring ends cross on their drawn legs is re-placed in the order the
  paths now head (`ports::reorder`), and the change is kept only when the moved edges cross
  fewer edges and hit no more nodes, frames, chips, labels or runs on top of or beside other
  edges. Fixture end crossings: 15 -> 10 static. `route()` does not re-sort (judging the
  sides cost a 75-edge drag frame about 1.2 ms); its routed end crossings stay at 21 (0.31.1
  base: 20).
- **Labels a redrawn path runs through are re-placed.** Besides the labels of edges the
  nudge or the port re-sort redraw, the labels those paths now cross are handed to the label
  stage, which keeps them off strokes and arrowheads where it can.
- **`route()` work accounting; drag frames are slower than the base.** The repair's scoring is charged by what it
  looks at (segment tests and distance samples) instead of per candidate point, finds the
  px an edge runs on top of or beside another as runs of samples (the distance to a segment
  is convex along a segment, so two bisections replace up to 512 samples) with one
  neighbour query per segment, scores an original against the accepted edges only when it is
  needed, and stops sampling a node once a path is through it. In `route()` the first pass
  only asks whether an edge runs on top of another, an edge that only enters a frame is left
  to the channel detour instead of the wide priced search, and an edge no remaining work can
  change is skipped. The nudge's spread has its own small budget in `route()`, and a path the
  nudge leaves alone keeps the router's 14 px corners there (only redrawn paths are judged for
  the wider rounding). The repair budget is the one under "Honest repair budgets" below: on
  the fixtures `route()` puts 3202 px of edges on top of each other (round 1: 3568) and
  9742 px cramped (12268). The nudge costs about 1 ms of a dense drag frame (scoring the
  spread legs, stair steps and roundings); see "Honest repair budgets" for drag times
  (G13 is not met by full `route()` frames on the densest diagrams).
- **Port respacing keeps orthogonal paths orthogonal.** When a respaced end moves past the
  far corner of its path's next leg, the leg after it slides along instead of being dropped
  (which cut a diagonal across the drawing).
- **Fixture gates.** Static ceilings tightened (bench-75 defects 35 -> 15, dense-lr 15 ->
  12, dense-td 15 -> 14, border px 1700 -> 540, gap floors raised) and a new
  `channels_keep_edges_apart_and_off_chips` gate (no edge through a title chip; overlap,
  cramped and hug px in both modes, `route()` at or below round 1). The static label-stroke
  ceiling is 47 (was 43): three labels beside sides re-sorted after the nudge, and one beside
  a labelled curve no longer rerouted for spacing, now sit on a neighbour's stroke. The
  routed cramped-run ceiling is 9800 px (was 9700) since `route()` stopped re-sorting ports.

- **Edge ends get distinct ports; `route()` picks flow-side entries.** Every drawn flowchart
  edge end, plain arrows included (not only start / cross / circle glyphs), now gets its own
  port: ends sharing a node or frame side are ordered by where their edges head and spaced
  up to 14px apart with the least total move, a crowded short side spills its outermost
  forward ends round the corner, and an incoming arrowhead never lands on an outgoing
  edge's start (diamonds, circles and stadium caps included). Both `scene()` and `route()`
  run it. `route()` (and sub-edges in `scene()` that fall back to a free curve) now follow
  the flow direction: a box ahead is left by its flow-out side and entered by its flow-in
  side (in `LR` frames are entered from the left, never top / bottom), a box behind gets a
  back-edge bowing past both ends, side-by-side boxes join on their facing sides, and a
  member joined to its own frame runs to the frame side nearer along the flow. Free-curve
  tangents are capped at half the border gap, so curves never double back.
  `box_edge_bezier` keeps its dominant-axis side rule but uses the same capped tangent.
  Output coordinates of most flowchart edges change.

- **Flowchart `scene()` and `route()` now end in one shared edge-finishing pass.** Both
  builders hand their scene to the same internal pipeline (port assignment, obstacle repair,
  label re-placement, canvas refit) and `to_svg` gained a hook for crossing gaps. The
  pipeline itself adds no output change: what changes comes from the stages listed under
  Fixed. The pass only grows the canvas (never shrinks it), and never shifts a `route()`
  scene's host-given positions.
- **The obstacle repair of edges is skipped on very large or far-flung drawings.** Above 400
  edges, or when the drawing is wider or taller than 1,000,000 px (or its bounds are not
  finite, e.g. NaN centres passed to `route()`), the repair under Fixed is off and every edge
  is drawn as the builder placed it. The cut-off is abrupt: a 401-edge diagram gets no
  rerouting at all.
- **Flowchart edge labels avoid more obstacles, and forced crossings show a gap.** Labels in
  `scene()` and `route()` now also keep clear of subgraph title chips and arrowheads (not
  only nodes, frame borders and other labels). A label is only moved when it covers one of
  those (or its edge was re-drawn); it then slides along its own line, preferring the half
  away from a busy hub and spots no other edge's stroke crosses, and steps half off or just
  beside its line only when no spot on it is clear — never more than one text line from it
  and never nearer another edge than its own, so every label still reads as its own line's.
  Where two edges must cross, the edge drawn under (chosen per crossing, see "Crossing gaps
  no longer read as a dashed edge" below) gets a `<mask>` (`id="<dom-id>-x<i>"`, or a content hash
  without a `diagram_dom_id`) cutting a small gap around the other edge, so it reads as
  passing beneath. Label positions and the SVG of crossing diagrams change; diagrams with no
  crossing gain no markup.
- **Wide layers stagger leaves; largest object centred.** A flowchart laid out more than
  4:1 broader than deep (a ribbon) is now narrowed towards 2.5:1: the breadth is re-packed
  after Brandes-Köpf, sibling subgraphs that share layers may be stacked one above the
  other, sources move down next to their targets, and half the leaves of the broadest
  layer step one layer out (graphviz `unflatten -l`). Each step is kept only when it saves
  breadth without adding edge crossings or edges through nodes beyond a small slack. The
  largest top-level subgraph is moved to the sibling slot nearest the breadth centre when
  that adds no crossing. A top-level node counts as the largest only when its area is at
  least 1.3× that of every other top-level node and of every other node on its layer;
  it then walks towards the middle of its layer (only through swaps that add no crossing)
  and, unless one of its edges is already drawn straight, slides at least 12 px into the
  free room towards the centre. Equal-size nodes keep their declaration order. This search
  (narrowing, subgraph slots and the largest-node walk and slide) runs only for diagrams of
  at most 600 nodes plus edges; larger generated graphs get the single crossing-minimised
  placement with no centring, as before. A subgraph's members that are fed only by one node outside it (a feeder in a nested child
  subgraph counts as inside) now pack into a grid from 3 members (edge-less members still
  from 4). A frame widened to cover a channel lane now stops short of its sibling frames,
  including a sibling that was widened first. Node positions change for ribbon-shaped
  flowcharts, for those with one clearly largest top-level node that sat off-centre, and
  for those whose largest top-level subgraph sat off-centre.
- **Forced crossings read as an under-pass at 1:1.** The gap cut into the under-edge is
  now 1.25 times its own stroke width plus a 1.5px halo on each side of the over-edge's
  stroke (it was a flat 3px; about 7.7px across on a default edge), so mask circles in the
  SVG are larger. The obstacle pass also prices
  a crossing three times higher (five corners' worth instead of under two), so a rerouted
  edge takes a free channel a few bends longer before it crosses another edge: fewer
  crossings, and rerouted paths change.
- **Crossing gaps no longer read as a dashed edge.** Which edge goes under is now chosen per
  crossing so that no edge collects a run of closely spaced gaps (three gaps each less than
  60px apart read as `-.->`). A greedy pass gives each gap to the edge where it chains least
  with the gaps already there (a back-edge under a forward one, then the edge with fewer
  gaps, then the shorter edge, then the later one only break ties); a bounded local search
  then moves gaps out of chains that still read as dashed, and finally evens out how many
  gaps each edge holds. The search is deterministic (it counts moves, not time) and capped
  at 3 moves per crossing (at least 1000 per drawing), so the search's work grows with the
  number of crossings and a drag frame grows by under 1 ms on the densest fixture. On the quality
  fixtures, edges that read as dashed fall from 31 to 10 (static) and 26 to 3 (`route()`),
  and the most gaps on one edge from 31 to 14 and 28 to 11. Long edges now often pass over
  where they used to go under, so the `mask` attributes and mask ids (`<dom-id>-x<i>`, `i`
  the under-edge) of crossing diagrams change, and the gap circles are smaller.
- **Edge labels never sit on a node while an arrowhead or stroke would do.** When no spot on
  its line is clear, a label now takes the spot that hides the least text: covering a node,
  a title chip or another label always ranks worse than covering any number of arrowheads
  or frame border lines. Some fallback label positions change.
- **Edge labels keep off arrowheads, other labels and strokes; label placement is cheaper.**
  What a label spot covers is now ranked, not weighed: hiding text (a node, a title chip,
  another label) loses to covering an arrowhead, which loses to a frame border line or a
  label nearer than 4px, which loses to merely crossing strokes, so a label never settles
  on an arrowhead while a spot that only crosses strokes exists. A label slides along the
  middle 70% of its drawn line (the far half of a hub edge first), then steps just beside
  it (wide labels also beside steep lines, up to twice the old reach; a label still hitting
  something sweeps across the whole line in finer steps), then tries the line's ends. Other
  labels' boxes plus 4px are a hard keep-out. The most constrained labels (fewest open spots,
  then hub edges, ties by edge index) are placed first, and up to three rounds re-try the
  labels a moved label might free. The edge pipeline's final label stage also moves a label
  that another edge's stroke runs through when a spot crossed by fewer strokes exists, even
  if its own edge did not change; the scene builders' pass before the edge stages only
  frees labels from what they cover. On the quality fixtures labels on arrowheads drop
  0 | 1 -> 0 | 0 (static | routed), crowded label pairs 1 | 0 -> 0 | 0, labels on other edges
  43 | 42 -> 34 | 27. The label stage's grids are packed, walked without allocating and
  share one pass over the fixed obstacles, distances are squared, and searches stop as soon
  as nothing can win: on the dense fixtures the stage costs about 1 ms per `scene()` /
  `route()`, about half of before, and `wide-labels` `scene()` drops from 1.3 to 0.2 ms.
  Many label positions change.
- **The quality yardstick counts crossings up to a shared end.** `quality::Metrics`
  `edge_edge_x`, the crossing gaps and the router's crossing count now include crossings
  within 16px of a node the two edges share (two ends on one side crossing on their port
  legs); `edge_edge_x` values are not comparable with earlier runs. `--details` also names
  parallel overlaps, unrelated edge pairs closer than 8px, and labels on nodes or
  arrowheads.
- **Large static diagrams render fast again.** The static obstacle repair's work budget is
  a quarter of what it was (the user diagrams it was tuned on spend under half of the new
  one), and above 400 edges no crossing gets a gap mask: finding the crossings of thousands
  of edges dominated the render and the masks doubled the SVG. Native release, `scene()` +
  `to_svg` on `examples/bench`'s diagrams: 2010 edges from about 1.1 s to 0.56 s (0.6 s
  before the quality work), 5050 edges from about 130 s to 4.3 s (5.0 s before), 400 edges
  from about 118 ms to 66 ms; a dense 100-edge one stays near 19 ms. Diagrams over 400
  edges lose their crossing gaps.
- **Rerouted paths keep off frame borders and parallel edges fan out.** The obstacle
  lattice now prices every step running along a frame border (within 10px, inside or out)
  at a quarter of a run beside another edge, so a path takes a free channel before it rides
  a border. Ends of parallel edges between one pair of ends are spread wider on a run
  flatter than the side's normal (up to 8x the 14px port spacing, as room allows), so two
  shallow curves no longer run 2px apart; in `route()`, parallel edges between one pair get
  their own offset in the cross-subgraph channel and between a node and a subgraph, as
  edges between nodes already did. Rerouted paths and some port positions change.
- **The quality yardstick counts shared corners and border runs.** `quality::Metrics`
  counts two edges touching (closer than 3px, nearly parallel, away from shared ends; or
  crossing twice within 16px) as an overlap (`overlap_pairs`, also counted in the new
  `corner_touch`), and measures edges riding a frame border within 7px for more than 40px
  (`border_runs`, `border_len`). The new columns come from `Metrics::late_fields` and are
  printed after the existing ones, so earlier column numbers stay; `tests/quality.rs`
  gates the fixtures' total `border_len`, and its `defects` ceilings for `bench-75` and
  `dense-td` routed are raised by the newly counted touches.
- **The quality yardstick measures cramping, dashed-looking crossings and drag cost.**
  New `Metrics::late_fields`, printed after the existing columns: `overlap_max` (longest
  overlapping run of one pair), `tight_pairs` / `tight_len` (unrelated edges parallel within
  12px for more than 24px), `hug_runs` / `hug_len` / `hug_max` (an edge along a frame border
  or an unrelated node side within 12px, away from its own ends), `edge_chip` (an edge
  through a frame title chip), `end_cross` (a crossing within 16px of an end both edges
  share, which reads as a junction), `xgap_max` / `dash_edges` (crossing gaps `to_svg` cuts
  into one edge, and edges whose gaps chain three or more within 60px of each other, which
  reads as a dashed edge), `lbl_crowd` (labels closer than 4px) and `ortho_edges` (edges drawn
  as orthogonal router paths). `quality::drag_frames` lists a drag benchmark's frames (each
  node along the drawing's diagonal and nudged 60px each way); `examples/quality.rs` adds
  `scene_ms` and, with `--drag`, the worst / mean `route()` frame and the frames over 8ms.
  `Report` gains `scene_ms`. No gate changes.
- **`route_partial` is incremental.** Only the edges a drag can affect go through the edge
  stages again. Drawn afresh: edges on a moved node or on a frame holding one, and edges
  whose base label covers or touches a node or an arrowhead (with the edge owning that
  head), since such a label stays there, or lands on the head once a port is respaced,
  while the lines are kept. Kept unless they now hit something: edges whose base path
  comes within 12px of a moved node's old or new box, of the strip a frame grew by or of
  its moved title chip. Every other edge keeps its base geometry and is a fixed obstacle
  the others are routed round; only a port it shares with a redrawn edge is spaced again,
  and its label moves only if it now covers something. A frame holding a moved node is
  drawn round its members as `route()` draws it (before this round it only grew, which
  left edges entering it on the wrong side once several members had moved: fanout-frames
  frame_side 180 vs `route()`'s 43 over the drag sweep). The repair budget follows the
  share of edges not kept, from 40 000 up to 60 000 units (detours scale the same way from
  20 000; the channel nudge moves only the redrawn edges' legs), and **when more than half the edges would be
  drawn afresh the frame is a plain `route()`**, identical to it and at its cost. A
  redrawn edge's label starts at its spot on the new line and moves only if it covers
  something; `route()` slides every label before routing, a second label pass that costs
  3-4ms of a dense frame and is left out here. Breaking: an unmoved edge whose base path
  the dragged node now covers is rerouted instead of kept verbatim, and an untouched
  edge's port may slide a few px when a redrawn edge joins its node side. On the dragged
  node's edges the output equals `route()`'s when nothing else changed (tested). `base`
  must be a full drawing at `base_centers` (the `scene()` output and its centres, or a
  `route()` of them), not a previous `route_partial` output. A base that no longer
  matches the graph now also falls back to `route()` when only a subgraph changed (renamed,
  or a node moved into or out of one), an edge's label text, style, end glyphs or
  metadata changed, or a node's text or shape changed (before, the stale edge or label
  was kept).

  Measured over `quality::drag_frames` (sums over all frames, `route_partial` vs a full
  `route()` of the same frame; "moved" = that share of the nodes already moved 15/10px
  from the auto layout before the drag, as an editor that compares every drag with its
  auto layout sees them):

  | fixture, nodes moved | edge-node pairs | overlap px | lbl_node | lbl_arrow | frame_side |
  |---|---|---|---|---|---|
  | dense-lr, 0 | 1237 vs 2630 | 464k vs 390k | 71 vs 61 | 110 vs 130 | 54 vs 57 |
  | dense-lr, 25% | 3330 vs 2375 | 611k vs 447k | 67 vs 63 | 109 vs 132 | 54 vs 57 |
  | dense-td, 0 | 733 vs 1020 | 906k vs 532k | 51 vs 56 | 58 vs 65 | 57 vs 60 |
  | dense-td, 25% | 1865 vs 1102 | 1125k vs 504k | 53 vs 56 | 55 vs 64 | 57 vs 60 |
  | bench-75, 0 | 630 vs 796 | 982k vs 1004k | 0 vs 0 | 0 vs 0 | 0 vs 0 |
  | bench-75, 25% | 1185 vs 823 | 1171k vs 1085k | 0 vs 0 | 0 vs 0 | 0 vs 0 |
  | wide-labels, 0 | 1 vs 1 | 876 vs 602 | 33 vs 26 | 24 vs 67 | 0 vs 0 |
  | fanout-frames, 0 | 181 vs 242 | 9k vs 26k | 0 vs 0 | 0 vs 0 | 48 vs 48 |
  | any fixture, 50% or 100% | identical (the frames are `route()`) | | | | |

  So a single drag from the auto layout is about as clean as `route()` (labels on
  arrowheads and nodes now match it: dense-lr was 231 / 158 before this change), but kept
  edges are not re-spread round the redrawn ones, so parallel overlap stays longer (dense-td
  1.7x), and with a quarter of the nodes already moved edge-node pairs and overlap are
  clearly worse than `route()` (up to 1.7x and 2.2x). On hand-written diagrams whose
  static drawing already has a label on an arrowhead, `route_partial` redraws those edges
  every frame: fewer labels on heads than before this change, but more overlap than a kept
  line, and still several times `route()`'s count. Time (native release, fastest of 3 per
  frame, machine load 7-20): worst single-drag frame 6.1-6.3ms dense-lr, 6.3-6.9ms
  dense-td, 2.7ms bench-75 (before this change 5.9-6.1 / 5.9-6.3 / 1.5); with a quarter of the nodes moved 6.9-13ms (frames past the half-redrawn
  line are `route()` frames); with half or all moved it is `route()`: 13-14ms worst on
  dense-lr / dense-td, i.e. **G13 is not met there**.
- **Honest repair budgets (G13).** The router's work units now follow time: one unit is one
  lattice vertex built (~17ns native); an A\* pop costs 6, the dead-end flood a third per
  vertex, and scoring is charged by what it looks at (four segment tests or distance samples
  per unit; the first scoring pass of every edge is free). The channel detours get a budget
  of their own, and the channel nudge keeps its own spread and scoring budgets. Budgets per
  `route()` repair: 300 000 (search and scoring), 120 000 (detours); per `route_partial`
  repair 40 000-60 000 / 20 000; the static scene keeps 1 000 000 / 120 000, so static output
  is unchanged. 300 000 is about the least that keeps the routed quality gates green (at
  280 000 bench-75 keeps overlaps and defects they reject), and a detour budget under
  100 000 leaves edges through nodes on a large hand-written diagram. Measured over
  `quality::drag_frames` (native release, fastest of 3 per frame, two runs): worst `route()`
  frame 10.6-10.7ms dense-lr, 12.6-13.1ms dense-td, 8.4-8.5ms bench-75 (round 1: 14.6 /
  14.6 / 7.4), 7.3ms the synthetic 75-edge diagram; most of the excess in the worst frames
  is the label stage. **G13 (worst drag frame <= 8ms native) is met by `route_partial` for a
  single drag from the auto layout (worst 6.1 / 7.5 / 3.8ms on the three dense fixtures),
  not by `route()`, and not by `route_partial` once more than half the edges are redrawn
  (it is then a `route()` frame, see above).**
- **Perf guards cover the fixtures.** The ignored `fixture_drag_perf_guard` drags every node
  of `dense-lr`, `dense-td` and `bench-75` through `quality::drag_frames`: `route_partial`
  must stay under 8ms a frame for a single drag from the auto layout (frames with most
  edges redrawn are `route()` frames and are not covered). Full `route()` frames are timed against the same 8ms and
  reported (worst frame and frames over), not asserted, since G13 is not met for `route()`
  yet; no looser ceiling is written down for it. `scene_perf_guard` bounds each fixture's
  static `scene()+to_svg` as a ratio to 0.31.1 (about twice the measured 2-26x). Run them
  one at a time: `cargo test --release --lib -- --ignored --test-threads=1 perf_guard`.
  Static `scene()+to_svg` against 0.31.1 is 2-40x on the fixtures and real diagrams
  (re-measured with the generated fixtures, native release, fastest of 7, machine load
  about 8: 1.9x `back-edge`, 3.3x `wide-labels`, 9.4x `fanout-frames`, 15.6-16.2x the
  dense fixtures, 24x `bench-75`), above the 5x aimed for: the channel router's repair (about 55% of the
  slowest static render, its budget binding) and the narrowing search that fixes a
  ribbon's aspect (about 20%) are most of it. A smaller static repair budget buys little
  time for much quality (at 60% of it `bench-75` static overlap 926 -> 2036 px for 14%
  less time), so it is kept. With the label stage budgeted, the label-heavy worst cases
  are router-bound: a hub with 40 labelled out-edges 19 ms (63x 0.31.1's 0.30 ms), 40
  unlabelled 23 ms (106x), 25 parallel labelled edges 7.3 ms (36x), 50 of them 30 ms (57x);
  the static repair grows about quadratically with edges sharing one channel. **The 5x
  aim is missed and needs an explicit decision.**
- **Layout search budget.** The ribbon narrowing and largest-subgraph centring may lay out at
  most 12 000 element placements per diagram (nodes plus edges per candidate), about twenty
  candidates of the largest searched graph; hand-written diagrams stay far below it. Centring
  is skipped when the largest subgraph already sits within the 5% it would have to gain, so
  a centred diagram no longer lays out every sibling slot (static `scene()` about 20% faster
  on such diagrams, same output).
- **Generated quality fixtures.** `tests/fixtures/quality/dense-lr.mmd`, `dense-td.mmd` and
  `fanout-frames.mmd` are replaced by the output of a new seeded generator,
  `examples/fixture_gen.rs` (`dense 1 TB`, `dense 17 LR`, `fanout 7 LR`): each has its own
  random nesting tree (up to three levels), node and edge counts, a labelled hub fan-out,
  long edges between top-level frames, back-edges into the hub and lorem labels; nothing
  is kept from the fixtures they replace. The two dense ones are harder than before (their
  long edges cross nested frames: 11 and 28 frame entries static), so every gate in
  `tests/quality.rs` measured on them is re-measured, and `tests/quality.rs` gates each
  fixture's `min_edge_gap` against a floor.
- **Label stage work budget (G13).** The edge-label stage now charges every item its
  queries look at (obstacles, stroke segments, other labels) against a budget per pass:
  100 000 units in `route()` / `route_partial` (about 1 ms native on crowded drawings),
  400 000 in the static scene. Past it, the labels not yet searched keep their own line's
  spot (a label left off its line goes back onto it at the spot nearest the preferred
  one). The real and fixture diagrams spend at most a third of it, so their output is
  unchanged; labelled edges sharing one channel no longer grow a drag frame without bound:
  worst `route()` drag frame 25 parallel labelled edges 17.8 -> 5.6 ms, 50 edges 61.8 ->
  15.9 ms, 100 edges 311 -> 23 ms, a hub with 40 labelled out-edges 15.6 -> 11.8 ms (now
  router-bound). There the labels the budget did not reach stay where the builder put
  them, so a few sit on other strokes or arrowheads (G11 traded for G13 on such drawings
  only). `fixture_drag_perf_guard` and `scene_perf_guard` gain both label-heavy cases.
- **Detours keep off the accepted edges; a stacked reroute no longer beats a frame crossing
  (G1).** The channel detour of `route()` and the static scene gets tracks an edge
  separation either side of every accepted straight leg over 96 px near the edge, and
  ranks its candidates by how many legs run within that separation of an accepted one
  before their length. A reroute (searched or detoured) that lies on another edge for over
  12 px no longer replaces an original whose only fault is crossing a frame: that edge
  keeps its free curve (an original through a node or a title chip still takes the reroute).
  On diagrams whose detours used to share lanes, `route()` keeps a channel between them
  (several hundred px less on top of other edges, fewer crossings) for an occasional
  frame entry. On `bench-75` `route()`: one frame entry and three defects more, 14 fewer
  crossings.
- **Crossing notches instead of dashes.** After the under-edge choice, a crossing whose gap
  would make a third gap within 60 px on its under-edge is drawn as a notch: the cut is only
  the over-edge's stroke plus the halo (about 4.5 px, against 7.7 px for a full gap), so
  the crossing still shows which line passes beneath without the line reading as `-.->`.
  `casing::crossings` reports the kind; `quality::Metrics` counts notches in a new
  `xnotches` column (after `ortho_edges`, so the timing columns of `examples/quality`
  move one to the right) and leaves them out of `xgap_max` / `dash_edges`. Dashed-looking
  edges on the fixtures: 9 -> 0 static, 4 -> 0 routed (bench-75 has 20 / 15 notches).
- **Dense crossings are drawn plain instead of cut (G1).** A line takes at most two cuts
  (gaps or notches) within any 100 px; a further crossing in that span gets no cut at all,
  as four to six cuts on one long line read as `-.->` even with notches. `dash_edges` now
  also counts an edge with three cuts, notches included, within `quality::DASH_WINDOW`
  (100 px): on the round-2 output it flagged the long `bench-75` lines the eye reads as
  dashed and the old 60 px chain of full gaps missed. Fixtures: 0 dashed both modes.
- **Title chips, header corner and arrowheads count in the repair.** `edge_chip` (and the
  router's chip score) now covers the chip grown up to the frame's top border and counts
  an edge that passes within `CHIP_SEP` (6 px), not only one that touches it; an edge
  ending on the frame itself still counts only on a touch. `route()` scores only a touch
  (the wider rule cost `bench-75` drags about 800 px of edges on top of each other). Ports
  on a straight side right under a title chip keep out of its shadow. The score gains a
  `head` term: crossings within an arrowhead plus a port zone (27 px) of either edge's end.
  A static reroute that rides along a node it cramps (or crosses another edge at its
  arrowhead) while riding sides 120 px more than the curve no longer replaces a curve that
  hides no node or chip. Gates: static tight 8 520 -> 9 350 px and hug 3 050 -> 3 110 px
  (legs that slipped past chips now take a lane beside another leg); routed `edge_chip` 2
  (`bench-75` legs into the frame the chip names, within 6 px of it, not through it).
- **No edge left through a node by a spent budget (G6).** After the repair, every edge still
  through an unrelated node gets a rescue detour that may cross frames but keeps every leg
  clear of nodes and chips, the edge through the most nodes first (its own 80 000 units).
  Routed `edge_node_x` on the fixtures 2 -> 0, now gated at 0 in both modes. In `route()`
  a reroute that leaves foreign frames may also run on top of another edge for up to 48 px
  per frame it leaves (the nudge spreads such a stretch); before, any such run kept the
  curve across the frames and along their borders.
- **Detour lanes keep off frame borders and crowded channels.** The channel detour adds
  tracks `FRAME_SEP` off the borders of the frames it may cross or run inside, ranks leg
  sets with a leg within a separation of an accepted leg or a border after the clear ones
  (before the rest of the score), and counts only clear leg sets towards its tries (at most
  24 lines looked at). A stair step under 20 px right after a searched path's port stub is
  folded into the port leg when the port can slide there on its side.
- **Static cost (not changed by this round, re-measured).** `scene()+to_svg` against 0.31.1,
  native release, fastest of 7, load about 8: `back-edge` 2.0x, `wide-labels` 3.4x,
  `fanout-frames` 9.8x, dense fixtures 16x, `bench-75` 23x. A static repair budget of 400 000 (from 1 000 000)
  saves 20-30% time but loses the round-1 wins (`bench-75` overlap 778 -> 3 672 px), and
  at 200 000 edges cross nodes again; the layout search and the nudge set a floor of about
  10x without any repair. `scene_perf_guard` now bounds each fixture at about 1.5x its
  measured ratio. **The 5x aim stays missed and needs the owner's sign-off.**

### Fixed

- **Edges route around nodes and frames, also in `route()`.** A new obstacle-aware pass
  reroutes only the edges that cross an unrelated node, enter a frame holding neither end,
  or run on top of another edge, on a sparse lattice with A\* search. It keeps clear of
  nodes and title chips, never steps back along the flow (no S-wiggles), spreads rerouted
  edges that share a channel, and rounds the corners. Back-edges in the interactive
  `route()` now bow around the nodes between their ends instead of cutting through them.
  Rerouted edges are drawn through `waypoints`, so their SVG paths change. Each edge is
  searched on a lattice built only round its own ends. All of it is bounded by a
  deterministic work budget, never by time: lattice vertices built, pruned and priced, A\*
  steps, and candidates scored. `route()` gets a small budget so a drag frame stays cheap:
  on a dense diagram the edges left over when it runs out keep their builder geometry. The
  static `scene()` gets a much larger one and is correspondingly slower to lay out (native
  release, measured: a 75-edge diagram from about 2 ms to about 19 ms, a 400-edge one from
  about 8 ms to 60-70 ms), so a host that re-renders `scene()` on every keystroke should
  debounce it. Spreading a shared channel is kept for an edge only when it adds no
  crossing, overlap or hit against the scene and the other edges.
- **A rerouted edge no longer lands on another edge's port.** When the obstacle pass moves an
  end to another side of its node, the ends on that side are spaced again (without spilling
  round corners), and the rerouted leg follows its port instead of doubling back.
- **`route()` no longer falls back to a free curve across the drawing.** When the obstacle
  pass's lattice is over its cap or its budget is spent, an edge still crossing a node or
  frame now gets an orthogonal channel detour (out along its source stub, across on a free
  channel line between the boxes or round the drawing's outside, in along its target stub),
  with its own small work budget, when that hits fewer nodes and frames. Before, it kept
  its single bezier, which on a dragged diagram could cut through a dozen boxes.
- **Rerouted edges keep off frame borders, labels and each other.** A rerouted leg running
  closer than 10px along a frame's border (inside or out) is moved out to 10px where no
  node is in the way; the lattice prices paths under another edge's label; and in `scene()`
  a reroute that only clears the nodes and frames but runs on top of another edge no longer
  stops the search: a later try may find one beside no edge. Among equal candidates the
  one hugging fewer frame borders and running under fewer labels wins.
- **`route()` no longer panics on a NaN or infinite centre.** A free curve's side point
  clamped its port with `f64::clamp`, which panics when a bound is NaN, so one bad drag
  value trapped the wasm module. The new clamps use `max` / `min`, and the route returns a
  scene as before the quality work.
- **`route()` draws a member joined to its own subgraph like `scene()`.** An edge between a
  node and a subgraph holding it now gets the static layout's straight stub to the nearer
  flow-side of the frame, with its label just outside the frame; before, the label sat on
  the short inner run and covered the node (and the arrowhead).
- **Ends on one side no longer cross at the node.** A side whose ends were already spaced
  was kept as drawn even when two neighbours sat in the wrong order and crossed on their
  legs; before routing such a side is now re-placed in heading order.

## [0.31.1] - 2026-10-27

### Fixed

- **Class and ER diagrams no longer clip nodes dragged past the canvas origin.**
  `class::route` / `er::route` keep caller positions verbatim, but their `to_svg` drew the
  canvas as `0 0 width height`, so a class or table dragged left of or above the origin fell
  outside the viewBox (and out of exported SVGs). The scene is now shifted into view and the
  canvas grown just enough; laid-out and in-bounds scenes render byte-identically. As with
  the flowchart `to_svg`, a shifted drawing's SVG coordinates are offset from the scene's,
  so hosts map pointer events through the rendered SVG.

## [0.31.0] - 2026-10-27

### Added

- **Markdown strings in flowchart labels.** ``"`**bold** _italic_`"`` in node, edge (pipe and
  inline) and subgraph labels: CommonMark-style `**` / `__` / `*` / `_` emphasis with
  flanking and rule-of-three handling, backslash escapes, multi-line bodies (indentation
  dropped, blank lines collapsed), and greedy word wrap of node labels at mermaid 11's
  200px markdown width. Headings, lists, links and other block or inline markdown stay
  literal, as in mermaid's default HTML labels; entity codes never act as markdown. The
  markdown is lowered to the existing `<b>` / `<i>` / newline label markup at parse time,
  so there is no public API change. Edge labels and subgraph titles stay single-line.
  Subgraph titles now render `<b>` / `<i>` markup (plain titles are unchanged). Diagrams
  without markdown strings render byte-identically.
- **Flowchart `click` statements.** Every mermaid form parses: `click ID[,ID…] [href] "url"
  ["tooltip"] [_self|_blank|_parent|_top]`, `click ID callback ["tooltip"]` and `click ID
  call fn(args) ["tooltip"]`, with line-numbered errors for a bad target, a tooltip after
  the target, or a missing url. A linked node is wrapped in `<a href xlink:href [target]>`
  (`rel="noopener noreferrer"` on `_blank`; `xmlns:xlink` declared on the `<a>`, so the
  root header is unchanged) and a tooltip replaces the node's `<title>`. Urls go through
  `model::sanitize_href`, a port of the `@braintree/sanitize-url` checks mermaid's
  default `strict` level uses: `javascript:` / `data:` / `vbscript:` urls, also hidden by
  percent or entity encoding or control characters, are not linked. Callbacks are kept by
  name and never run. Links land only on nodes that already exist (no phantom nodes), and
  tooltips reach later ones, as in mermaid. `to_mermaid` round-trips links, tooltips,
  targets and callback names. New: `model::NodeLink`, `model::LinkTarget`,
  `model::sanitize_href`, a `Graph::links` field (non-breaking: `Graph` has a private
  field) and a `SceneNode::link` field (non-breaking: `#[non_exhaustive]`). Diagrams
  without `click` render byte-identically.
- **Flowchart `linkStyle`.** `linkStyle <n>[,<n>…]` and `linkStyle default`, each with an
  optional `interpolate <curve>`, style edges by mermaid's link index (source order, fan-out
  pairs, `~~~` and subgraph links included; out-of-range and forward indices fail with
  mermaid's message). `stroke`, `stroke-width`, `stroke-dasharray`, `fill` and `color`
  (label text) are drawn; arrow, cross and circle markers get a variant in the edge colour,
  and a styled width uses a fixed-size arrowhead. A later `linkStyle` for an index
  replaces the earlier one; the default merges under it. `interpolate` sets the edge curve.
  `to_mermaid` writes one resolved `linkStyle` line per styled link, numbered in emitted
  order. `stroke-width` takes 0 to 1000px (negative, non-finite or larger widths are
  errors). New: `model::LinkStyle` and an `EdgeMeta::style` field (non-breaking:
  `EdgeMeta` is `#[non_exhaustive]`). Diagrams without `linkStyle` render byte-identically.
- **`accTitle` / `accDescr` accessibility statements.** `accTitle: …`, `accDescr: …` and
  the multi-line `accDescr { … }` block parse with mermaid's rules (value to end of line,
  `;` and `%%` included; case-sensitive keywords; last one wins; block indentation and
  blank lines folded). The title replaces the SVG's `<title>` / `aria-label`; the
  description becomes a `<desc>` right after it, referenced by `aria-describedby` with a
  content-hashed id. Flowchart, state, class, sequence and ER diagrams store and render
  them, and `to_mermaid` round-trips them; pie, journey, timeline, gitGraph and
  architecture accept the lines without drawing them yet (those models have all-public
  fields, so storing them would break struct literals). Diagrams without these statements
  render byte-identically. New: `acc_title` / `acc_descr` fields on `Graph`,
  `ClassDiagram`, `SequenceDiagram` and `ErDiagram` (non-breaking: each has a private
  field), `scene::A11y` and `scene::to_svg_a11y_with`.
- **Flowchart edge ids and edge metadata.** `A e1@--> B` names an edge on every operator
  form (inline and `|pipe|` labels, markers, dotted, thick, long, `~~~`); like mermaid's
  `${diagramId}-${id}`, the path gets `id="flowmaid-<hash>-e1" data-id="e1"`, where
  `flowmaid-<hash>` is a content-hashed (deterministic) id written on the root `<svg>`
  only when the diagram has edge ids or animation. `e1@{ … }` (one line or several, a
  YAML subset read without a new dependency) sets `animate` / `animation` (mermaid's
  `edge-animation-fast` / `-slow` class plus its dash-animation CSS, written once in
  `<defs>` and scoped to the SVG: `#flowmaid-<hash> .edge-animation-fast`, keyframes
  `flowmaid-<hash>-dash`, so an inlined SVG never restyles its host page or another
  diagram) and `curve` (all
  thirteen mermaid names; unknown = `basis`). Fan-out, duplicate-id and
  metadata-before-edge semantics follow mermaid; `class` / `style` on an edge id no longer
  mint a stray node. `to_mermaid` round-trips ids and metadata. New: `model::EdgeMeta`,
  `model::EdgeAnimation`, `model::EdgeCurve` (`from_mermaid`, `mermaid_name`), and a `meta`
  field on `Edge`, `SubEdge` and `SceneEdge`; `EdgeMeta` is `#[non_exhaustive]` like
  `Edge` / `SubEdge` (set it on an edge from `Graph::add_edge`: `g.edges[i].meta.id =
  Some(…)`). Diagrams without ids render byte-identically.
- **Mermaid v11 node metadata (`A@{ shape: cyl, label: "DB" }`).** Accepted after a node id
  (and after its bracket shape or `:::class`) in every statement position, on one line or
  several. All mermaid registry shape names parse: the 15 families with a flowmaid
  equivalent draw it exactly, the rest fall back to the nearest existing shape (`text`,
  braces and `bolt` draw borderless), and invalid names fail with mermaid's own `No such
  shape: X.` / `… Shape names should be lowercase.` messages. `label` replaces the label
  and, as in mermaid 12, is markdown (`**bold**`, `_italic_`, wrapping, like a
  ``"`…`"`` label) unless `labelType: string` / `text` keeps it plain; `icon`, `img`,
  `form`, `pos`, `w`, `h`, `constraint` are accepted and not drawn. A nested `{…}` value
  is reported as such (the block ends at its first `}`, as in mermaid), not as an
  "unclosed collection". `id@{ … }` on a subgraph id is validated and ignored. No public API change.
- **`flowchart-elk` header.** Accepted as an alias of `flowchart` with the same direction
  rules; the ELK layout hint is dropped (`to_mermaid` writes `flowchart`).

- **Flowchart edge markers (#59).** Cross ends (`--x`, `-.-x`, `==x`), circle ends
  (`--o`, `-.-o`, `==o`) and two-way links (`<-->`, `<-.->`, `<==>`, `x--x`, `o--o`) parse
  on every line style and length, with `|label|` and inline (`-- text --x`,
  `<-- text -->`) labels, render with the matching glyph at each end, and round-trip
  through `to_mermaid`. `--x` / `--o` no longer fail with "inline edge label … is never
  closed". New `model::Marker` / `model::EdgeEnds`, `Graph::add_edge_with_ends`, and an
  `ends` field on `Edge`, `SubEdge` and `SceneEdge`; `EdgeKind` is unchanged (a marker
  edge is the matching open kind, so consumers that only know `EdgeKind` draw a plain
  line).

- **Trapezoid and asymmetric bracket shapes.** `A[/text\]` (trapezoid), `A[\text/]`
  (inverted trapezoid) and `id>text]` (mermaid's asymmetric `odd`) parse, drawn as the
  same nearest look-alikes as their `@{ shape: … }` names (the `[/ /]` and `[\ \]`
  parallelograms and a rectangle). A slanted label now ends at whichever of `/]` and
  `\]` comes first, as in mermaid's lexer. No public API change.
- **Opt-in transparent background** ([#62](https://github.com/go-routine-id/flowmaid/issues/62)).
  `SvgOptions::transparent` omits the full-canvas white `<rect>` for every diagram type
  (`render_svg_advanced`, each `*_with` writer, plus new `render_advance_svg_with`,
  `render_advance_text_svg_with`, `render_advance_routed_with`,
  `render_advance_routed_with_lanes_with`, `fold::render_compact_with` and
  `fold::render_compact_titled_with`); CLI `--transparent`. Default output is unchanged
  byte-for-byte. Text and edge colours are unchanged (still dark, tuned for a light
  background), so transparent output can be hard to read on a dark page; theming is
  tracked in [#57](https://github.com/go-routine-id/flowmaid/issues/57).

### Changed

- **Breaking (minor bump required):** `SvgOptions` gained the public field `transparent`
  and is now `#[non_exhaustive]`. Outside the crate, struct literals no longer compile
  (not even with `..Default::default()`); build it with `SvgOptions::default()` and assign
  the fields you need. This makes future option fields non-breaking. Release this as
  0.31.0, not 0.30.x.
- A pipe edge label ``|"`x`"|`` is now a markdown string (label `x`), as in mermaid; it
  used to keep the backticks.
- **Mermaid's marker-letter rule applies.** A letter glued to the end of an operator is
  a marker, as in mermaid: `A---oB` is now a circle edge to `B` (was an open line to
  `oB`), and `A --xray` a cross edge to `ray`. Separate the id with a space to keep it.
  Code that builds `model::Edge` / `model::SubEdge` with struct literals must add
  `ends: Default::default()` and `meta: Default::default()`.
- **`model::Edge` and `model::SubEdge` are `#[non_exhaustive]`.** Fields stay public to
  read, but downstream code can no longer build them with struct literals (this release
  already breaks those by adding `ends` and `meta`), so future fields won't break it again. Build
  edges with `Graph::add_edge` / `Graph::add_edge_with_ends`; `SubEdge`s come from the
  parser.
- **Unquoted inline labels end at the first closer, as in mermaid.** Mermaid's lexer
  tries its closing rule (`[xo<]?--+[-xo>]`, `[xo<]?==+[=xo>]`, `[xo<]?-?.+-[xo>]?`)
  before every edge-text character, so edge text ends at the first match, even
  mid-word, and an `x` / `o` / `<` right before the closer belongs to it; flowmaid now
  does the same. `A -- go--on --> B` becomes a two-way circle edge `A o--o n` labelled
  `g` plus `n --> B` (was one edge labelled `go--on`); `A -- hello--x B` is a cross edge
  labelled `hell`; `A --xfer--> B` becomes `A --x fer --> B`; `A -. t -.-x B` and
  `A -. t ..-x B` are labelled `t` (were `t -` / `t .`); `A -- to--x --> B` and
  `A -- use --xml flag --> B` are now errors. Quote the label to keep it whole:
  `A -- "go--on" --> B`. Quoted text is never scanned for a closer, so
  `A -- "a --> b" --> B` and `A -. "a .-x" .-> B` now parse too.
- **Node `style` / `classDef` `stroke-width` must be 0 to 1000px.** Negative widths,
  `NaN` / `inf` and larger values were accepted and wrote invalid or 300-digit SVG
  numbers; they are now "invalid stroke-width" errors, the same check `linkStyle` uses.
  `to_mermaid` drops a programmatic width outside that range, as it already dropped
  non-finite ones.
- **Glyph ends sharing a node side are spread apart.** When an edge end on a box's side
  carries a start, cross or circle glyph, the ends on that side are spaced up to 14px
  apart so the glyphs stay readable. Sides without such glyphs render exactly as before.

### Fixed

- **Markdown emphasis is linear.** Matching `*` / `_` runs used to rescan every earlier
  run per closer, so a 128 KB label of `_*` took seconds; it now uses CommonMark's
  "openers bottom" bound and a linked delimiter list (256 KB: milliseconds).
- **`SceneNode::link` re-sanitises urls.** A `Graph` filled in through the API (not the
  parser) with a `javascript:` / `data:` url no longer hands it to host apps through the
  scene; the unsafe `href` is dropped and the rest of the link kept.
- **`classDef` / `style` accept a bare item after a property.** Mermaid splits style
  values on every comma, so `stroke-dasharray: 9,5` leaves a stray `5` that it keeps as a
  no-op; flowmaid now ignores it too, so the `classDef animate …` example from mermaid's
  flowchart docs parses. A statement that starts with a bare item is still an error.
- **`@{` in label text no longer opens a metadata block.** Inside a bracket shape label,
  a `|pipe|` label or an inline `-- text -->` label, `@{` is plain text, as in mermaid's
  lexer. It used to join the following lines into one statement and fail with "'@{'
  metadata block is never closed" (or swallow the next statement). Regression from the
  multi-line `@{ … }` support in this release cycle.
- **Accessibility statements inside multi-line labels and `@{ … }` blocks.** A line inside
  a multi-line markdown string or `@{ … }` block is label / YAML text, so `accTitle:` /
  `accDescr` there no longer sets the diagram's title or description (or eats the label
  line), and `…`"] --> B; accTitle: x` on the line that closes a markdown string works.
- **YAML block scalars in `@{ … }` follow js-yaml.** A `>` folded scalar keeps a
  more-indented line on its own line with its extra indent instead of folding it, and a
  `|` / `>` line indented less than the first content line is "bad indentation", as in
  mermaid, instead of being accepted.

- **Subgraph frames no longer overlap (#60).** Sibling subgraph boxes never intersect
  and nodes are drawn only inside their own frames: a box widens only for edge lanes laid
  out inside it, sibling clusters keep one left-to-right order on every rank with straight
  sides, and LR/RL layouts reserve room for each box's title strip.
- **Edges to a subgraph id are ranked (#60).** `A --> sub` (and state composites) now
  places the subgraph's contents below `A` instead of on `A`'s rank, so a TB chart of
  subgraphs no longer collapses into one row. Four or more edge-less members of a subgraph
  are packed into a grid, unless the subgraph sets a `direction` across the chart's flow.
- **Edges reach nodes at the top of a subgraph.** The title-strip room no longer inflates
  the node itself, so arrows end on the visible border instead of 26px short.

- **Edge labels no longer hide nodes or frame borders (#61).** A label too wide for the
  gap between its two ends grows that gap until it clears them (and, when an end sits in
  a subgraph, that frame's border); a label still covering a node, a frame border line or
  an earlier label slides along its own edge to the nearest clear spot, and a self-loop's
  label steps out past its loop. In TD/BT a fan of labels sharing one gap gets a row each;
  in LR/RL the gap only grows to its widest label, since the labels separate across the
  flow. Labels that cover nothing keep their exact spot.
- **Arrows, em dashes and emoji are measured at about 1em (#61).** Text containing `→`,
  `—` or symbols from the arrows / misc-symbols / dingbats blocks was measured as narrow
  Latin letters, so node boxes clipped it. The measure is shared by every diagram type,
  so sequence diagrams whose messages contain these glyphs come out a few pixels wider
  too.
- **Subgraph titles are not clipped by the canvas edge.** A title running past the
  canvas is cut with `…` to fit its frame, like a title running into a sibling frame.
- **`<br/>` in a subgraph title draws a new line, as in mermaid.** Titles used to be
  joined into one line and then cut with `…`, losing most of it. Each line now gets its
  own row (the frame's header grows to fit, in every direction); only a line still too
  wide for its frame is cut, and a cut drops a dangling separator (` ·`, `-`, `,`, `:`)
  before the `…`. `model::Subgraph::title` now carries `\n` for each `<br/>`, and
  `to_mermaid` writes it back as `<br/>`.
- **An edge between a member and its own subgraph stays off the members.** `C --> G`
  (or `G --> C`) where `C` sits inside `G` is drawn as a short stub from `C` to the
  nearer frame side along the flow, its label just outside the frame. In LR/RL the curve
  used to cross `C` with its label on top of it; in TB/BT it doubled back over the node.
- **Colliding edge labels are placed in near-linear time.** Obstacles are bucketed on a
  grid and spots along an edge are sorted lazily, so a 2000-edge labelled fan renders in
  about 0.2s instead of 7s. Placement is unchanged.

Layout changes are confined to diagrams with subgraphs, edge labels that collided with a
node, label or frame border, and text containing the re-measured glyphs; every other
diagram renders byte-identically.

||||||| parent of 6481359 (fix(advance): make the crossing guarantee survive the diagram it is in)
## [0.30.0] - 2026-09-07

### Fixed

- **Dragged node positions no longer swap nodes between lanes.** `render_advance_routed`
  and `render_advance_routed_with_lanes` consumed `positions` in declaration order while
  documenting — and while `layout_advance` emits — lane order. A host that read the scene,
  moved one node and re-rendered teleported the others. Positions are now mapped through
  the layout's own order, so they cannot drift from the array the caller was handed.
- **Lane boxes are sized by their own nodes when lanes nest.** `build_lanes_with_widths`
  matched a flat depth-first lane index against an enumeration of top-level lanes, so with
  `[A[A1, A2], B]` the nodes in `A1` counted toward `B` and `B` was drawn as if empty.
- **The visible node's anchor is reachable again.** `hit_test` took the globally nearest
  anchor and discarded it when it belonged to another node, leaving the top node's own
  anchor unpickable whenever an occluded one sat slightly nearer; the search is now scoped
  to the node under the point.
- **An edge separator inside a label is text.** `a[A] { p[x---y] }` failed with
  `edge references unknown node 'a[A] { p[x'`; any label containing `---`, `-->`, `==>` or
  `-.->` was unusable. The edge parser and every guard now share one bracket- and
  quote-aware scanner, and separator precedence is unchanged.
- **A one-line lane block accepts bare ids.** `lane l "L" { a }` was swallowed whole —
  title `L" { a }`, no nodes, no error — because the node-shape disambiguation guard ran
  before the lane branch.
- An anchor id may not contain `:`; `parse_end` refuses it in an `@`-reference, so such an
  anchor could be declared but never used.
- A `style from-->to` target matching no edge is an error for plain node pairs too, not
  only for terminal references.

### Fixed

- **Advance arrow-marker ids no longer collide between diagrams, and no longer change
  between runs.** The id came from a process-global counter, so two advance SVGs
  rendered separately and inlined on one page both emitted `advance-arrow-1` and every
  arrow in the second took the first one's colour — the counter gives uniqueness only
  *within* one process. It also meant the same diagram rendered differently each time,
  against the crate's byte-identical output guarantee. Ids now carry a hash of the
  scene, which gives both: stable per diagram, distinct between diagrams.
- The hashing helper is shared with sankey's gradient ids (`scene::DefsKey`) instead of
  being written twice.

### Added

- **Advance terminals** — an edge end can now reference a *sub-element* or a *named
  anchor*, not only a node side: `node.element@anchor`, `node@anchor`, `node.element`,
  composably to any depth (`.` descends, `@` names an anchor, `:` picks a side).
  Text DSL: a node opens a `{ ... }` block holding `anchor <id> <side> [offset]`,
  `layout column|row`, and sub-element declarations (nestable, and writable on one
  line: `core1[Core 1] { anchor irq right }`). JSON: nodes take `anchors`, `elements`
  and `layout`; `from`/`to` accept the reference grammar.
  - Sub-elements are laid out without coordinates — stacked compartments or a row —
    and the node grows to fit (an explicit `w`/`h` is clamped to that minimum). A
    sub-element side may be used only if it reaches the node boundary — never `top`,
    where the label band sits; an interior side is a parse error, not a lead that
    pierces a sibling or the label.
  - The scene carries each node's placed `elements` (flat, `parent`-linked) and
    resolved `anchors`, and each edge's `from_point` / `to_point` and `from_end` /
    `to_end`; `scene_to_json` emits them. `AdvanceScene` gains `anchor_at` and
    `element_at`, and `AdvanceHit` gains `Element` and `Anchor` variants.
  - `style a.x@p-->b.y` styles exactly that terminal edge (and errors when it matches
    none); a plain `style a-->b` still styles every edge between the two nodes.
  - Sub-elements need a `rect` or `rounded` node; any other shape is refused at parse
    time — inside a diamond, six of eight compartment corners fell outside the outline
    and could not be picked.
  - A lane block may be written on one line, like a node block. `lane l "L" { a[A] }`
    used to swallow the title and the node without a word.
  - An id ending in a side keyword (`a:right`) is refused: every edge would read it as
    node `a` on its right side, so it could never be referenced. `a:b` is still fine.
  - Text and JSON accept the same sub-element nesting depth (16); the multi-line block
    form was one short.
- `examples/advance_terminals.mmd` and a README section; the approved design is in
  `docs/design/advance-terminals-and-router.md`.

### Fixed

- A ported edge no longer runs back through its own source or target, nor through a
  third node. With `d:right --> b:top` and `b` to the left, the channel used to sit at
  centre height and cut across both nodes; it now moves to the nearest clear gap —
  above, below, or between the two nodes — and every node counts as an obstacle.
  Parallel ported edges keep their fan. Ported edges that were already clear are
  byte-identical.
- **Edges attach to the node they name.** `route_edges` indexed scene nodes in
  declaration order while layout emits them in lane order, so with lanes `A, B` and
  nodes `n1@A, n2@B, n3@A` the edge `n1 --> n2` was drawn to **n3**. Scene nodes are
  now looked up by id.
- Edge labels move with their routes when the canvas is shifted to fit — `label_pos`
  was the one coordinate `fit_canvas` left behind, so a label could sit 100 px off its
  edge for explicit-coordinate and dragged diagrams.

### Changed

- **Ids may no longer contain `.` or `@`** — they are reserved by the reference
  grammar. A diagram that used them (`a.b[X]`) parsed before and now gets a
  line-numbered error naming the offender.
- `AdvanceHit` has two new variants (`Element`, `Anchor`); an exhaustive `match` on it
  needs two more arms. `AdvanceNode`, `AdvanceEdge`, `AdvanceSceneNode` and
  `AdvanceSceneEdge` gain fields; struct-literal construction outside the crate needs
  them. Every existing text or JSON input still parses identically.

## [0.29.2] - 2026-09-01

### Fixed

- `swimlane-beta` is recognised and refused explicitly. Mermaid added the type in
  v11.16, but flowmaid's catalogue recorded the token as `swimlanes`, so the real
  header was never registered and fell through to the flowchart parser — which
  reported `unknown edge operator near: '-beta'`. The README's standing claim of an
  explicit error for every known mermaid header holds again.

## [0.29.1] - 2026-08-31

### Fixed

- **Style values can no longer close the SVG attribute they are written into.**
  A `fill`, `stroke`, `color`, `dash`, or `label-fill` value carrying a quote could
  end its attribute and add markup of its own, so rendering an untrusted diagram
  could inject content into the SVG. Both quote forms mattered: `scene.rs` emits
  attributes with double quotes and `architecture.rs` with single ones.

  Reachable from a diagram's own text through flowchart `style` / `classDef`, the
  advance text DSL, the advance JSON node/edge `style` objects, and the advance
  diagram-level `style` block (`lane_fill`, `lane_stroke`, `text_color`,
  `edge_color`, `label_fill`). `gitGraph` and `architecture-beta` fill their node
  styles from the palette, so only an embedder driving the scene API can put text
  in those — they are covered for the same reason.

  Control characters are now dropped rather than escaped. XML 1.0 forbids them
  even as a numeric reference, so a single NUL in a colour or a label used to make
  the whole document unparseable.

  Colours are escaped at the render site rather than rejected at the parser.
  `Graph` and `NodeStyle` are public with public fields and the crate advertises
  the scene API for embedders, so a check in the parser would leave the
  programmatic path unprotected — and rejecting quotes would also turn away valid
  CSS such as `fill:url('#grad')` and break the `to_mermaid` round trip. The
  render site is the only boundary every colour actually crosses.

### Fixed

- **Sankey gradient ids are namespaced per diagram.** Ids were `fmsk0..N`, derived
  from the link index alone, so two sankey SVGs inlined on one page — which the docs
  site does — made every ribbon in the second resolve to the first's gradient, taking
  its stop colours *and* its `userSpaceOnUse` geometry. The id now carries a hash of
  the scene, which keeps output byte-identical across runs while making a collision
  between different diagrams effectively impossible.
- **Sankey config numbers must be finite and non-negative.** `f64::from_str` accepts
  `NaN` and `inf`, and they reached the SVG as `x="NaN"` or `viewBox="0 0 600 inf"`.
  `parse_sankey` already refused a non-finite *link* value; config numbers now get the
  same guard and fall back to their default.
- **An overflowing sum no longer produces infinite geometry.** Every link value can be
  finite while their sum reaches `+inf`, which became `height="inf"`. Sums are
  saturated, so the diagram draws — squashed — instead of emitting unparseable SVG.
- **Computed totals no longer leak float noise into labels.** A node total is a sum, so
  `0.1 + 0.2` rendered as `A (0.30000000000000004)`; it now reads `A (0.3)`.
- **`linkColor` and `nodeAlignment` ignore case**, like the YAML booleans beside them.
  `linkColor: Gradient` used to fall through to a CSS colour named "Gradient" and paint
  the ribbons black; `nodeAlignment: Left` silently laid out as `justify`. A value that
  is a real colour keeps its spelling, since CSS `var(--Name)` is case-sensitive.
- **`config.sankey` is read only as a direct child of `config`.** A `sankey` key nested
  under another namespace (`config.themeVariables.sankey`) silently reconfigured the
  diagram.
- The diagram-type count in `README.md` and `docs/index.html` was stale (eleven and ten
  against twelve shipped).

## [0.29.0] - 2026-08-31

### Added

- **`sankey-beta` diagram** — mermaid's CSV grammar (`source,target,value`, exactly
  three fields), double-quoted fields with `""` as one literal quote, `%%` comments,
  and `sankey` accepted as a spelling variant. Nodes are created on first mention and
  keyed by label, as in mermaid.
  - Layout follows d3-sankey: a node sits at its **longest** path from a source so
    every ribbon points rightwards, its thickness is the larger of inflow and outflow,
    and nodes are ordered within a column by neighbour barycentre to reduce crossings
    (ties keep declaration order, so the SVG stays a stable function of the input).
  - Ribbons are cubic-bezier bands; gradient ids come from the link index, never a
    counter, so output stays byte-identical across runs.
- **`config.sankey.*` read from YAML frontmatter** — `width`, `height`, `linkColor`
  (`gradient` default, plus `source` / `target` / any CSS colour), `nodeAlignment`,
  `showValues`, `prefix`, `suffix`, `nodeWidth`, `nodePadding`. Every default matches
  mermaid's `config.schema.yaml`. Unknown keys are skipped and an unparsable value
  keeps its default, so config for other diagram types never breaks a render.
  Frontmatter was previously accepted and thrown away.
- `examples/sankey.mmd`, a README section, and a docs-site row.
- All four `nodeAlignment` modes behave as d3-sankey defines them: `left` keeps a
  node's own depth, `justify` (default) flushes sinks right, `right` pushes each
  node as far right as its distance to a sink allows, and `center` pulls a
  source-less node up against its earliest target.

### Fixed

- **Colour values are escaped before they reach an SVG attribute.** An unescaped
  `linkColor` could close the `fill="..."` attribute and add markup of its own,
  so a diagram rendered from untrusted `.mmd` could inject content into the SVG.
- A column whose nodes all have value 0 no longer pins the scale for the whole
  diagram — it now constrains nothing, instead of capping every other column at
  1 px per unit.
- A cycle no longer inflates the column count. Depth is computed over a
  topological order with the loop-closing edges left out, which bounds it at
  `n - 1`; blind relaxation used to add a column per pass and shove every node
  against the right edge with ribbons pointing backwards.
- A column taller than the configured canvas grows the canvas instead of drawing
  nodes past the bottom edge.
- A node is now at least as tall as the ribbons it carries. Node heights and
  ribbon thicknesses were clamped to a minimum independently, so a node with many
  tiny flows had ribbons hanging outside the rectangle they left.
- `showValues` understands the YAML 1.1 booleans (`False`, `no`, `off`, `0`, ...);
  only the exact lowercase `false` used to switch it off.
- A quoted config value followed by a `#` comment no longer keeps its quotes, and
  a `#` inside the quotes stays part of the value.
- Characters between a closing `"` and the next comma in a sankey row are an error
  rather than silently discarded, so a typo cannot quietly re-target a flow.

## [0.28.1] - 2026-08-31

### Added

- **`timeline` diagram** — `title` / `section`, `period : event[: event...]` rows,
  `:`-continuation lines, `LR` / `TD` direction, `%%` and `#` comments, and `<br>`
  folding. `LR` draws sections side by side on one shared axis, `TD` stacks them.
- The rest of the Mermaid catalogue is now *recognised* — `requirementDiagram`,
  `quadrantChart`, `sankey` / `sankey-beta`, `xychart-beta`, `block-beta`,
  `packet-beta`, `radar-beta`, `treemap` / `treemap-beta`, `kanban`, `zenuml`, and
  the `C4*` family — so they fail with an explicit "not supported yet" instead of
  being parsed as a flowchart. Previously `quadrantChart`, `C4Context`, `kanban`
  and `radar` rendered a nonsense SVG and exited 0, while `sankey-beta` failed with
  the misleading `unknown edge operator near: '-beta'`.
- `architecture` is accepted as a spelling variant of `architecture-beta`. The
  dispatch already declared the alias, but the header was never recognised, so a
  bare `architecture` diagram fell through to the flowchart parser.
- Example fixture `examples/mindmap.mmd` — the last diagram type without one.

### Fixed

- The flowchart-only `parse()` no longer denies a diagram type the crate can
  actually parse. `mindmap`, `journey`, `gitGraph`, `architecture-beta`, and
  `timeline` now point at `parse_document()` like the other types, instead of
  answering with a self-contradictory `not supported yet (supported: ... mindmap ...)`.
- `flowmaid --help` advertised the supported headers without `timeline`.
- The crate description and `render_svg`'s doc comment likewise omitted `timeline`.

### Changed

- Recognised diagram headers live in one table (`DIAGRAM_HEADERS`) that drives
  header matching, the "supported: ..." list quoted by both parser entry points,
  and the CLI `--help`. Five hand-maintained lists had to agree before; three of
  them had already drifted.
- `parser::supported_types()` is public, so embedders and the CLI quote the list
  the dispatch actually implements.

## [0.28.0] - 2026-08-30

### Added

- **Advance text DSL quality upgrade** (`render_advance_text_svg`):
  - Brace-scoped **nested lanes** — `lane id "Title" { ... }` opens a child scope;
    nodes attach to the innermost open lane, a standalone `}` closes it.
  - `config` directive — `margin`, `lane_gap`, `node_gap_y`, `lane_pad_x/y`,
    `lane_title_h`, and `order declaration|topology`.
  - `<br/>` line breaks in node labels, edge labels (`-->|a<br/>b|`), and lane titles.
  - Mermaid-style styling — `classDef`, `class a,b name`, `id::class` shorthand,
    and `style` lines targeting nodes (`style a fill:#fee`) or edges
    (`style a-->b color:#188038,dash:4 2`).
  - **Ported edges** — `a:right --> b:top` pins the anchor sides with orthogonal
    routing; edges without sides keep the automatic routing byte-identical.
  - **Edge-label collision avoidance** — labels dodge other nodes and already-placed
    labels; untouched labels stay byte-identical.
- **Per-element styling in JSON** — nodes/edges accept a `style` object
  (`fill`/`stroke`/`stroke-width`/`color`; edges add `dash`/`label-fill`), and edges
  accept `from_side`/`to_side` (`left|right|top|bottom|auto`).
- **Per-color arrow markers** — one `<marker>` per resolved edge color (first-seen,
  deduplicated), so a styled edge's arrowhead matches its stroke.
- **Scene hit-testing** — `AdvanceHit` and `AdvanceScene::{hit_test, node_at,
  edge_at, lane_at, nearest_node}` for drag-and-drop picking (shape-precise for
  diamonds and circles).
- **CLI** — `flowmaid --advance-text <file.mmd>` renders the text DSL.
- **Docs & examples** — README section, docs site entry, fixture
  `examples/advance_swimlane.mmd`, and example `examples/advance_text.rs`.

### Changed

- Version bumped to 0.28.0 (minor — all additions are backward-compatible).

## [0.27.0] - 2026-08-30

### Added

- Nested horizontal lanes, corridor routing, and a text DSL for the advance /
  swimlane engine.

## [0.26.2] - 2026-08-30

### Added

- Advance swimlane engine enhancements.

## [0.26.1] - 2026-08-30

### Fixed

- Drag-positioned advance content no longer clips out of the canvas.

### Docs

- Advance swimlane module documented on the docs site.

## [0.26.0] - 2026-08-30

### Added

- Advance swimlane diagram module with JSON input (`render_advance_svg`,
  `layout_advance`, `render_advance_routed*`).

### Docs

- Diagram-type counts synced.

## [0.25.0] - 2026-08-30

### Added

- Opt-in responsive SVG viewport via `render_svg_advanced`.

### Fixed

- Mindmap sibling overlap via footprint-aware wedges.

## [0.24.1] - 2026-08-30

### Fixed

- Per-end arrowheads for architecture edges.

## [0.24.0] - 2026-08-30

### Added

- `architecture-beta` polish: icons, bidirectional arrows, group qualifiers, and
  centered layout.
