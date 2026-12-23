
# Fused filament fabrication (FFF/FDM)

**FFF** (trademarked FDM by Stratasys) is material extrusion with a
thermoplastic filament. A stepper-driven **extruder** pushes 1.75 mm filament
into a **hot end** where it melts (PLA ~200 °C, ABS ~240 °C, PETG ~235 °C), and a
nozzle (typically 0.4 mm) deposits beads onto a heated bed, layer by layer.

```mermaid
flowchart LR
  SPOOL["Filament spool"] --> EXT["Extruder gear"]
  EXT --> HOT["Hot end (melt zone)"]
  HOT --> NOZ["Nozzle 0.4 mm"]
  NOZ --> BED["Heated bed"]
  BED --> PART["Part built layer by layer"]
```

**Volumetric flow** sets the speed limit. The cross-section of a deposited bead
is roughly layer height $h$ times line width $w$, so for print speed $v$ the
required flow is:

$$\dot{V} = w\,h\,v.$$

A hot end that can only melt ~10 mm³/s caps how fast you can print at a given
layer height. Increase $h$ and the achievable feedrate $v$ for fixed flow drops:

```plot
{"title": "Max print speed vs layer height (flow-limited)", "xLabel": "layer height h (mm)", "yLabel": "max speed v (mm/s)", "xRange": [0.1, 0.4], "yRange": [0, 320], "grid": true, "functions": [{"expr": "10/(0.4*x)", "label": "v = Vdot/(w h), Vdot = 10 mm^3/s, w = 0.4 mm", "color": "#2563eb"}]}
```

Key parameters: **layer height** (detail vs time), **infill** density/pattern
(strength vs weight), **wall/perimeter count**, **print/bed temperature** and
**cooling**. Strength is anisotropic — bonds between layers (Z) are weaker than
beads within a layer (XY), so orientation matters.

**Next:** stereolithography — printing with light-cured resin.
