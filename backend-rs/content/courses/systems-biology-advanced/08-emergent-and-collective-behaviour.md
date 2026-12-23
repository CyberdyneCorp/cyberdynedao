
# Emergent and collective behaviour

The most striking emergent properties appear across **populations** of cells.
**Quorum sensing** lets bacteria estimate their density via a diffusible
autoinducer; when its concentration crosses a threshold the population switches
behaviour synchronously (bioluminescence in *Vibrio fischeri*, biofilm and
virulence programs). This is cell–cell **communication** producing a coordinated,
all-or-none group decision no single cell could make.

Other collective phenomena include **synchronised oscillations** (coupled
genetic clocks entraining), **pattern formation** via **Turing**
reaction–diffusion instabilities (a short-range activator with a long-range
inhibitor spontaneously breaks symmetry into spots and stripes), and
**spatial self-organisation** in development and tissues. The common thread:
local rules plus coupling yield global order — emergence again, now in space and
across many cells.

```mermaid
flowchart LR
  CELL["Cell secretes autoinducer"] --> DIFF["Diffusion / accumulation"]
  DIFF --> THR["Threshold crossed"]
  THR --> SYNC["Synchronised group response"]
```

Quorum sensing is itself a sharp, density-dependent switch — group response is
near-zero below a critical density and saturates above it:

```plot
{"title": "Quorum sensing: response vs population density", "xLabel": "cell density", "yLabel": "group response", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(5/x)^6)", "label": "group response", "color": "#16a34a"}]}
```

**Next:** check your understanding of the state of the art.
