
# Solid-state and materials chemistry

In the **solid state**, properties emerge from extended structure rather than
discrete molecules. **Crystalline** solids have periodic lattices (described by
**unit cells** and the 14 Bravais lattices); **amorphous** solids lack long-range
order. Close-packing (FCC, HCP) and **Bragg's law** ($n\lambda = 2d\sin\theta$)
underpin X-ray diffraction structure determination.

```mermaid
flowchart LR
  SOLID["solid"] --> CRYS["crystalline (periodic lattice)"]
  SOLID --> AMOR["amorphous (no long-range order)"]
  CRYS --> METAL["metallic"]
  CRYS --> IONIC["ionic"]
  CRYS --> COV["covalent network"]
  CRYS --> MOL["molecular"]
```

**Band theory** explains electrical behaviour: overlapping atomic orbitals form
continuous **bands**, and the **band gap** $E_g$ between valence and conduction
bands sorts materials into **metals** (no gap), **semiconductors** (small gap)
and **insulators** (large gap). Conductivity in a semiconductor follows a
thermally activated, Arrhenius-like rise:

```plot
{"title": "Semiconductor carrier population vs temperature factor", "xLabel": "temperature factor (arb.)", "yLabel": "relative conductivity", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "thermally activated", "color": "#2563eb"}]}
```

Defects, doping and nonstoichiometry tune properties — enabling LEDs,
perovskite solar cells, zeolite catalysts, superconductors and battery cathodes.

**Next:** the metals that run living cells.
