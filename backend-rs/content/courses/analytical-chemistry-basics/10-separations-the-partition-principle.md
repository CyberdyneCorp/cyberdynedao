
# Separations & the partition principle

Real samples are mixtures; analysis usually needs the analyte **separated** from
interferences first. Every separation rests on one idea: a species distributes
between two phases according to a **partition (distribution) coefficient**

$$K_D=\frac{[\text{A}]_{\text{stationary}}}{[\text{A}]_{\text{mobile}}}.$$

Two species with different $K_D$ travel at different effective speeds and pull
apart. **Liquid-liquid extraction** shakes the sample with an immiscible
solvent; the fraction extracted depends on $K_D$ and the phase-volume ratio, and
multiple small extractions beat one large one. **Solid-phase extraction (SPE)**
traps analytes on a sorbent cartridge, washes away matrix, then elutes a clean
concentrate.

```mermaid
flowchart LR
  M["Mixture in mobile phase"] --> P["Contact stationary phase"]
  P --> R["Partition by K_D"]
  R --> F["Fast species (low K_D)"]
  R --> S["Slow species (high K_D)"]
  F --> O["Separated outputs"]
  S --> O
```

Repeating partition continuously along a column turns a single equilibrium into
thousands of stages — the basis of chromatography. The more a species favours
the stationary phase, the longer it is retained, and a larger spread in $K_D$
gives cleaner resolution.

```plot
{"title": "Fraction extracted vs partition coefficient", "xLabel": "partition coefficient K_D", "yLabel": "fraction extracted", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating extraction", "color": "#16a34a"}]}
```

**Next:** a quick check of the basics.
