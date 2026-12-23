# From schematic to PCB: footprints, layers & the EDA flow

The schematic says *what connects*; the **layout** decides *where the copper
goes*. The bridge between them is the **footprint**.

## Symbol vs footprint

Every part has two faces in an EDA tool:

- a **symbol** (schematic) - the electrical shape and pin **functions**;
- a **footprint** (layout) - the physical **copper pads**, drill holes, and
  silkscreen outline that the real part solders to.

A resistor symbol is one zig-zag; its footprint might be an 0402, 0603, or
through-hole package - same electrical part, very different copper. Picking the
wrong footprint is the single most common way to make a board that arrives and
**does not fit the parts**.

```mermaid
flowchart LR
  SCH["schematic (symbols + nets)"] --> NET["netlist"]
  NET --> LAY["layout (footprints)"]
  LAY --> ROUTE["route copper to match netlist"]
  ROUTE --> DRC["design rule check"]
  DRC --> GBR["gerbers + drill + BOM"]
```

The **netlist** is the handoff: an exported list of every net and which footprint
pads sit on it. The layout tool shows unrouted connections as thin lines
("ratsnest") that you replace with real copper traces.

## Layers and copper

A PCB is a sandwich. Even a simple 2-layer board has:

- **Top / bottom copper** - the signal and power traces.
- **Soldermask** - the green (or other colour) coating; it *opens* over pads.
- **Silkscreen** - the white printed text: reference designators, outlines, logos.
- **Drill** - the holes for vias and through-hole pins.

Copper is specified by **weight** in ounces per square foot; 1 oz copper is about
35 microns thick. Thicker copper carries more current for the same width - which
is exactly what the trace-width lab computes.

## The EDA tools in practice

**KiCad** (free, open source) and **Altium Designer** (commercial, industry
standard) share the same flow: capture a schematic, assign footprints, push to
layout, route, run DRC, and export manufacturing files. KiCad is dominant in
education, hobby, and increasingly in industry; Altium dominates large commercial
teams with its library management and high-speed tooling.

```matlab
% Copper cross-section vs current capacity (more area -> more current)
oz = 1; thick_um = 35*oz;          % 1 oz ~ 35 um
width_mm = 0.5;
area_mm2 = thick_um/1000 * width_mm;   % cross-sectional area
```

```python
oz = 1; thick_um = 35*oz           # 1 oz ~ 35 um
width_mm = 0.5
area_mm2 = thick_um/1000 * width_mm    # cross-sectional area
```

> **Practical insight:** assign and **check every footprint against the part's
> datasheet** before routing. A swapped pin order or a 0.1 mm pad-pitch error is
> invisible on screen and fatal on the bench.

**Next:** what the board is actually made of - stackup and materials.
