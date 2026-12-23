
# Iron-carbon & heat treatment

Steel is iron with up to ~2 wt% carbon, and its behaviour is read off the
**iron-carbon (Fe-Fe₃C) diagram**. The key phases and reactions:

- **Ferrite (α)** — BCC, soft, low carbon solubility.
- **Austenite (γ)** — FCC, high carbon solubility, stable above ~727 °C.
- **Cementite (Fe₃C)** — hard, brittle iron carbide.
- **Eutectoid** at 0.76 wt% C, 727 °C: $\gamma \rightarrow \alpha + \mathrm{Fe_3C}$,
  forming the lamellar **pearlite**.

What makes steel so versatile is that **cooling rate decides the structure**,
captured by **TTT (time-temperature-transformation)** curves. Slow cooling gives
soft pearlite; very fast **quenching** traps carbon into hard, brittle
**martensite** (a diffusionless transformation), which is then **tempered** to
restore toughness.

Hardness rises sharply with carbon content (more cementite/martensite):

```plot
{"title": "Steel hardness rises with carbon content", "xLabel": "carbon content (wt%)", "yLabel": "hardness (HRC, schematic)", "xRange": [0, 1.0], "yRange": [0, 70], "grid": true, "functions": [{"expr": "20 + 55*sqrt(abs(x))", "label": "quenched hardness vs %C", "color": "#dc2626"}]}
```

The standard heat-treat sequence:

```mermaid
flowchart LR
  A["Austenitise (heat into gamma)"] --> Q["Quench fast -> martensite (hard, brittle)"]
  Q --> T["Temper (reheat) -> tempered martensite (tough)"]
  A --> S["Slow cool -> pearlite (soft, ductile)"]
```

Annealing, normalising, quenching and tempering are all just paths on this
diagram — the same alloy spanning a 5× range in strength.

**Next:** how parts actually fail — fracture, fatigue and creep.
