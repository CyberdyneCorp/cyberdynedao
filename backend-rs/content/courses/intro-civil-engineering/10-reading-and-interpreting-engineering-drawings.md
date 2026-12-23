# Reading and interpreting engineering drawings

A design has to be **communicated** to the people who build it, and the
universal language for that is the **technical drawing** plus its
supporting documents. Learning to read them is a core literacy of the
profession.

A construction project is not one drawing but a coordinated **set**, each
discipline contributing its own:

- **Architectural** - spaces, layout, finishes, the overall form.
- **Structural** - foundations, beams, columns, slabs, reinforcement.
- **Installations** - electrical, hydraulic (water and sewage), HVAC.
- **Site and topographic** - the terrain, levels and location.

Drawings use standard **views** to describe three-dimensional reality on
paper:

- **Plan** - a horizontal cut seen from above (the layout of a floor).
- **Elevation** - a straight-on view of a face (a facade).
- **Section (cut)** - a vertical slice revealing what is inside.
- **Detail** - a zoomed-in view of a connection or component.

Two conventions make drawings readable everywhere:

- **Scale** - the ratio of drawing to reality. A **1:100** plan means
  1 cm on paper is 100 cm (1 m) in the world; a 1:50 detail is twice as
  large. Always read the scale before measuring anything.
- **Title block and legend** - every sheet carries a title block (project,
  discipline, author, date, revision) and a legend explaining its
  symbols, line types and hatching.

A quick scale worked example:

```text
Reading a scale
---------------
Real length = drawing length * scale factor

On a 1:100 plan, a wall drawn 4.5 cm long:
  real = 4.5 cm * 100 = 450 cm = 4.50 m

On a 1:25 detail, a bar drawn 3.2 cm:
  real = 3.2 cm * 25 = 80 cm = 0.80 m
---------------
Always confirm the sheet's scale before scaling any dimension.
```

```mermaid
graph TD
    SET["Project drawing set"] --> ARCH["Architectural"]
    SET --> STRU["Structural"]
    SET --> INST["Installations"]
    SET --> TOPO["Site and topographic"]
    ARCH --> VIEWS["Views plan elevation section detail"]
    STRU --> VIEWS
    VIEWS --> READ["Read with scale title block and legend"]
    READ --> BUILD["Builders execute the design"]
```

Remember: a drawing set is a coordinated language - know the views, always
check the scale, and read the title block and legend before you trust a
dimension.
