
# Protein dynamics and allostery

A folded protein is not a frozen statue but a fluctuating ensemble exploring
**conformational substates** across timescales from picosecond bond vibrations to
millisecond domain motions. These dynamics enable function: induced fit in
binding, gating in channels, and catalytic cycles in enzymes.

**Allostery** is regulation at a distance: a ligand binding one site changes
activity at another, distinct site. The classic models are **MWC**
(concerted: the whole oligomer flips between tense T and relaxed R states) and
**KNF** (sequential: subunits change one at a time). Allostery underlies
oxygen transport by haemoglobin and feedback inhibition of metabolic enzymes.
Techniques such as NMR relaxation dispersion, HDX-MS and single-molecule FRET
report these motions.

```mermaid
flowchart LR
  E["Effector binds allosteric site"] --> CONF["Conformational shift"]
  CONF --> ACT["Activity at active site changes"]
  CONF --> MWC["MWC: concerted T <-> R"]
  CONF --> KNF["KNF: sequential"]
```

Cooperative (allosteric) ligand binding gives a **sigmoidal** saturation curve,
sharper than hyperbolic binding — here a Hill curve with coefficient 2:

```plot
{"title": "Cooperative binding (Hill, n=2)", "xLabel": "[ligand] (relative)", "yLabel": "fractional saturation", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "Hill n=2", "color": "#16a34a"}]}
```

**Next:** the steady-state kinetics of enzymes.
