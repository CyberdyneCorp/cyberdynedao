
# Powder bed fusion: SLS, SLM, DMLS, EBM

**Powder bed fusion (PBF)** spreads a thin powder layer with a recoater, fuses
the cross-section with a focused beam, lowers the build platform and repeats.
The variants differ by material and heat source:

- **SLS** — laser **sinters** polymer powder (nylon PA12); no support needed,
  the powder cake holds the part.
- **SLM / DMLS** — laser **fully melts** metal powder (Ti-6Al-4V, AlSi10Mg,
  316L); requires supports and an inert (Ar/N₂) atmosphere.
- **EBM** — an **electron beam** melts metal in vacuum at high preheat, giving
  low residual stress but coarser resolution.

```mermaid
flowchart LR
  HOPPER["Powder hopper"] --> RECOAT["Recoater spreads layer"]
  RECOAT --> SCAN["Beam scans cross-section -> fuse"]
  SCAN --> LOWER["Platform lowers by layer t"]
  LOWER --> RECOAT
  SCAN --> PART["Fused part in powder bed"]
```

A central parameter is **packing density** of the powder bed; loose powder packs
only ~50-60% of solid, and full melting must close that porosity. Particle size
distribution (PSD), typically 15-45 μm for laser metal AM, governs spreadability
and minimum layer thickness. Build rate rises with layer thickness but at the
cost of resolution and melt stability:

```plot
{"title": "PBF build rate vs layer thickness", "xLabel": "layer thickness t (mm)", "yLabel": "build rate (cm^3/h)", "xRange": [0.02, 0.1], "yRange": [0, 40], "grid": true, "functions": [{"expr": "350*x", "label": "rate ~ hatch x speed x t", "color": "#2563eb"}]}
```

**Next:** the physics of the laser melt pool and energy density.
