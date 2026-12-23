
# The alphabet of lines

Every line on a drawing has a defined meaning and weight, codified in ASME Y14.2
and ISO 128. Reading a drawing is largely reading its lines. The two governing
weights are a **thick** line (visible/cutting, roughly 0.5–0.7 mm) and a **thin**
line (hidden, center, dimension, extension, roughly 0.25–0.35 mm), giving a
contrast ratio near 2:1 so the part outline pops.

The core set:

- **Visible (object) line** — thick, continuous: edges you can see.
- **Hidden line** — thin, dashed: edges behind material.
- **Center line** — thin, long-short-long: axes of symmetry and holes.
- **Dimension & extension lines** — thin, continuous, with arrowheads.
- **Cutting-plane line** — thick, where a section is taken.
- **Phantom line** — thin, long-dash-dash: alternate positions, adjacent parts.

```mermaid
flowchart TB
  L["Line on drawing"] --> VIS["Thick continuous -> visible edge"]
  L --> HID["Thin dashed -> hidden edge"]
  L --> CEN["Thin long-short -> center / axis"]
  L --> DIM["Thin with arrows -> dimension"]
  L --> CUT["Thick -> cutting plane"]
```

A precedence rule resolves overlaps: a **visible** line wins over a hidden line,
which wins over a center line. Get the lineweights and precedence right and the
drawing is legible at a glance; get them wrong and a machinist reads the wrong
geometry.

**Next:** arranging the six principal views into a coherent multiview drawing.
