# craft-effects

3-D effect geometry on [`kurbo::BezPath`](https://docs.rs/kurbo): Extrude & Bevel, Revolve, Inflate and
Rotate (a turned flat plane) as projected, shaded vector faces, with directional lights, flat and
gradient shading, classic (Lambert and Blinn) shading, cast shadows, back-to-front paint order, a
vector visibility cut for revolved solids, face maps for art placed on a face, and triangle meshes.
The crate depends on `kurbo`, `craft-geom` and `craft-pathops` and on no application. It draws nothing itself: no
windowing, GPU or document types.

The crate is carved from VectorCraft's `crates/three-d` (`vectorcraft-three-d`) at
[`storytold/vectorcraft` commit `4eff0e1c0a4b0fd05407ca7f4b4798c254e1260b`](https://github.com/storytold/vectorcraft/tree/4eff0e1c0a4b0fd05407ca7f4b4798c254e1260b/crates/three-d)
(2026-12-07; the directory last changed in `5236a7bcebcc7e8694a7734f78bb5ee5ab92e521`). Every carved
source file says which file it comes from. Vector, diagram and slide editors all draw bevelled and
extruded shapes, and can share it.

Licence: MIT OR Apache-2.0, as VectorCraft and this repository.

## What changed in the carve

- Shapes go in as `kurbo::BezPath` (the sealed trait `SolidPath`), and outlines come out as
  `BezPath` through `Face::path`, `Facet::path`, `VisibleFace::path`, `ShadowCaster::path` and
  `ShadowCaster::path_on`. VectorCraft's anchor-and-handle path model is kept as a private module,
  copied from `crates/geom/src/path.rs` of this repository at
  `91e416000a06d4bab34a2ad94e2de47a59b0a904`, so the solids themselves are unchanged.
- The path booleans come from `craft-pathops` (VectorCraft's used `vectorcraft-pathops`), which takes
  `craft-geom`'s `PathData`; the private path model goes to it and back through `kurbo::BezPath`.
- Left out: `fold` (packaging dielines folded in 3-D).
- Left out: the physically based `material` of a face (VectorCraft's `material.rs`, on `craft-pbr`),
  with the `material` option, the `highlight` of a face and the two tests of it. It can come back as a
  feature of this crate.

The algorithms, their limits and their other tests are VectorCraft's.

## Use

```rust
use craft_effects::{BezPath, Extrude, FillRule, Rect, View, extrude};
use craft_effects::kurbo::Shape;

let square = Rect::new(0.0, 0.0, 100.0, 100.0);
let path: BezPath = square.to_path(0.1);
let view = View { rotation_x: 20.0, rotation_y: 30.0, ..View::default() };
let facets = extrude(&path, FillRule::NonZero, square, Extrude { depth: 40.0, ..Extrude::default() }, view)?;
// Back to front: fill each facet's path with its colour times `brightness`.
for facet in &facets {
    let (_outline, _shade) = (facet.path(), facet.brightness);
}
# Ok::<(), String>(())
```

Lengths are the units of the input path and angles are degrees. `bounds` is the box the rotation and
perspective are centred on, usually the bounds of the art. View space is x right, y down, z toward
the viewer.

| Effect | Builder | Result |
|---|---|---|
| Extrude & Bevel | `extrude`, `Extrude`, `Bevel` | `Facet`s, back to front |
| Rotate | `plane` | `Facet`s |
| Inflate | `inflate`, `inflate_each`, `inflate_together`, `Inflate` | `Facet`s |
| Revolve | `revolve`, `revolve_facets`, `Revolve` | `Face`s or `Facet`s |
| Visibility cut | `visible_faces` | `VisibleFace`s, from Revolve's `Face`s |
| Cast shadow | `*_shadowed`, `ShadowCaster`, `Shadow` | a `BezPath` on a plane behind the solid |
| Mesh | `*_mesh`, `*_meshed`, `Mesh` | triangles with positions and normals |

A bevel has one of five built-in cross-sections (`BevelShape::Classic`, `Rounded`, `Cove`, `Step`,
`Ogee`) or a custom `BevelProfile` of up to 64 points, with a width, a height, a repeat count and a
space between repeats. One `Bevel` describes the front edge; `both_sides` mirrors it to the back.
Different front and back bevels are not offered.

This is a painter's algorithm, not a depth buffer: intersecting surfaces can have ambiguous
visibility.

## Limits

A builder returns an error, not a panic, for a shape past its bounds or with coordinates that are not
finite. Options are clamped to their ranges.

| Bound | Value |
|---|---|
| Faces of one solid (`MAX_OBJECT_FACES`) | 163,840 |
| Points sampled from the outlines of a solid or a plane | 65,536 |
| Points of a Revolve profile | 16,384 |
| Pieces of one curved edge | 64 |
| Faces given to the visibility cut | 32,768 |
| Work, grid references, fragments and output points of the visibility cut | 16,000,000; 2,000,000; 1,024 per face; 262,144 |
| Lights (`MAX_LIGHTS`) | 10 |
| Points of a custom bevel profile | 64 |
| Extrusion and inflate depth | 0 to 2,000 |
| Bevel width and height; repeat; space | 0 to 1,000; 1 to 32; 0 to 0.9 |
| Taper; twist | 0.01 to 1; 0 to 360 degrees |
| Perspective (`MAX_PERSPECTIVE`) | 0 to 160 degrees |
| Cast shadow: faces and blur (`MAX_SHADOW_FACES`, `MAX_SHADOW_BLUR`) | 327,680; 1,000 |

The booleans are bounded by the `Limits` of `craft-pathops` (see its README, which also says what happens to a panic
inside `linesweeper` on WebAssembly).
