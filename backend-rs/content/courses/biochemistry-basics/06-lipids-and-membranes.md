
# Lipids and membranes

**Lipids** are defined by solubility, not structure: they are hydrophobic or
amphipathic molecules that dissolve in organic solvents. **Fatty acids** are
long hydrocarbon tails ending in a carboxyl group; **saturated** chains pack
tightly and are solid (butter), while a *cis* double bond kinks the chain
(**unsaturated**, oils) and lowers the melting point.

The key membrane lipid is the **phospholipid**: a polar phosphate head plus two
fatty-acid tails. Being **amphipathic**, in water phospholipids spontaneously
self-assemble — driven by the hydrophobic effect — into a **bilayer**, the
foundation of every biological membrane.

```mermaid
flowchart LR
  FA["Fatty acids + phosphate head"] --> PL["Amphipathic phospholipid"]
  PL -->|"hydrophobic effect in water"| BL["Lipid bilayer"]
  BL --> MEM["Selectively permeable membrane"]
  MEM --> COMP["Compartments + electrochemical gradients"]
```

The bilayer is a two-dimensional fluid: lipids and proteins diffuse laterally
(the **fluid-mosaic model**), with fluidity tuned by chain saturation and
cholesterol. A membrane is selectively permeable — small nonpolar gases cross
freely while ions need transporters — letting cells maintain the gradients that
power transport and signalling. Passive flux across the membrane follows a
saturating relationship as carrier transporters become occupied:

```plot
{"title": "Carrier-mediated transport rate vs concentration", "xLabel": "external concentration (mM)", "yLabel": "transport rate (a.u.)", "xRange": [0, 12], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturable carrier", "color": "#2563eb"}]}
```

**Next:** nucleic acids and the central dogma of molecular biology.
