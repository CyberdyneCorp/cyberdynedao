# Manufacturing & assembly: gerbers, fab & soldering

A finished layout is not a board - it is a set of **manufacturing files** that a
factory turns into copper, then into a populated assembly.

## The output package: gerbers and friends

- **Gerber files (RS-274X)** - one file per layer (copper, soldermask,
  silkscreen), describing shapes as 2D apertures. The universal fab language.
- **Excellon drill file** - hole positions and sizes.
- **Pick-and-place / centroid file** - X, Y, rotation of each part for the
  assembly robot.
- **BOM** - what to populate.
- Increasingly, **ODB++** or **IPC-2581** bundle all of this into one
  intelligent file.

```mermaid
flowchart LR
  LAY["layout"] --> GBR["gerbers + drill"]
  LAY --> CPL["pick-and-place"]
  LAY --> BOM["BOM"]
  GBR --> FAB["fab: bare board"]
  CPL --> ASM["assembly: populated board"]
  BOM --> ASM
  FAB --> ASM
```

Always open the gerbers in a **viewer** before ordering - it is the last chance to
catch a missing soldermask opening or a mirrored layer.

## Fab tolerances

Manufacturing is physical, so everything has a **tolerance**: board thickness
(+/- 10%), hole position, copper width (etching eats some copper), soldermask
registration. Design with margin - do not put a 0.15 mm trace right next to the
0.15 mm clearance limit and a 0.15 mm fab tolerance.

## THT vs SMT

| | Through-hole (THT) | Surface-mount (SMT) |
|--|---------------------|---------------------|
| Mounting | leads through drilled holes | pads on the surface |
| Density | low | high (both sides, tiny parts) |
| Assembly | wave/hand solder | solder paste + reflow oven |
| Strength | very mechanically strong | needs care for big/heavy parts |
| Use | connectors, power, prototyping | almost everything modern |

**SMT reflow** is the dominant modern process: a stencil deposits **solder paste**
on the pads, a robot places parts, and the board passes through a **reflow oven**
whose temperature profile melts the paste. The profile matters - too cool and
joints do not form, too hot and parts cook:

```plot
{"title": "SMT reflow temperature profile (preheat, soak, reflow, cool)", "xLabel": "time (s)", "yLabel": "temperature (C)", "xRange": [0, 300], "yRange": [0, 260], "grid": true, "functions": [{"expr": "min(150, 1.3*x)*(x<=120) + (150 + (x-120)*0.3)*(x>120)*(x<=180) + (170 + (x-180)*2.0)*(x>180)*(x<=220) + max(50, 245 - (x-220)*2.5)*(x>220)", "label": "oven profile"}]}
```

The curve climbs through **preheat**, holds in the **soak** (activates flux),
spikes through the **reflow** peak (~245 C for lead-free), then cools.

## Design for manufacture (DFM)

DFM is designing so the factory can actually build it cheaply and reliably:
adequate trace/space, thermal reliefs on pads tied to planes, room between parts
for the pick-and-place head, fiducial marks for the camera, and panelization (many
small boards in one panel) for efficient assembly.

```matlab
% Will a 0.15 mm trace survive a 0.04 mm etch tolerance with a 0.15 mm gap?
trace = 0.15; etch_tol = 0.04; gap = 0.15;
min_final_gap = gap - etch_tol;     % worst-case gap after etching
ok = min_final_gap > 0.1;           % keep margin above the rule
```

```python
trace, etch_tol, gap = 0.15, 0.04, 0.15
min_final_gap = gap - etch_tol      # worst-case gap after etching
ok = min_final_gap > 0.1
```

> **Practical insight:** the cheapest reliability win is **margin** - back off
> from the absolute fab minimums. A board that is 10% looser than the rules yields
> better, assembles faster, and reworks easier.

**Next:** compute trace width from current in a runnable lab.
