
# The plasma membrane: the fluid mosaic

Every cell is wrapped in a **phospholipid bilayer**. Each phospholipid is
**amphipathic**: a hydrophilic phosphate head and two hydrophobic fatty-acid
tails. In water the tails hide inward, heads face out, spontaneously forming a
~5 nm bilayer — the lowest free-energy arrangement.

The **Singer–Nicolson fluid mosaic model** describes this bilayer as a
two-dimensional fluid studded with proteins that drift laterally. Components:

| Component | Role |
|-----------|------|
| Phospholipids | the fluid barrier |
| Cholesterol | buffers fluidity; stiffens at warm, fluidises at cold |
| Integral proteins | transporters, channels, receptors |
| Glycolipids/glycoproteins | the glycocalyx, recognition |

```mermaid
flowchart LR
  HEAD["Hydrophilic heads (outside)"] --> CORE["Hydrophobic tail core"]
  CORE --> HEAD2["Hydrophilic heads (cytosol)"]
  PROT["Integral / peripheral proteins"] --> CORE
```

**Membrane fluidity** depends on temperature and lipid composition. Above the
transition temperature the bilayer is a disordered liquid; below it gels.
Unsaturated tails (with kinks) and cholesterol broaden the transition. A simple
sigmoid captures the fraction of fluid (disordered) lipid versus temperature:

```plot
{"title": "Lipid order-to-fluid transition", "xLabel": "temperature (relative)", "yLabel": "fraction fluid", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "fluid fraction", "color": "#dc2626"}]}
```

**Next:** the organelles enclosed by such membranes.
