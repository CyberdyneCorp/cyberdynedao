
# Organelles and the endomembrane system

Eukaryotic cells divide labour among **organelles**. The **endomembrane system**
is a connected set of compartments that synthesise, modify and traffic proteins
and lipids.

- **Rough ER**: ribosome-studded; folds and glycosylates secretory and membrane
  proteins entering the lumen.
- **Smooth ER**: lipid synthesis, calcium storage, detoxification.
- **Golgi apparatus**: cis-to-trans processing, sorting and packaging.
- **Lysosomes**: acidic (pH ~4.5) hydrolase-filled recycling centres.
- **Peroxisomes**: oxidative reactions, breakdown of fatty acids.

The **secretory pathway** moves cargo via vesicles:

```mermaid
flowchart LR
  RER["Rough ER (synthesis/folding)"] --> COPII["COPII vesicles"]
  COPII --> GOLGI["Golgi (cis -> trans)"]
  GOLGI --> SEC["Secretory vesicles"]
  SEC --> PM["Plasma membrane / exocytosis"]
  GOLGI --> LYS["Lysosomes"]
```

Vesicle budding is driven by coat proteins (COPII outbound from ER, COPI
retrograde, clathrin at the plasma membrane and Golgi). Each compartment keeps a
distinct chemistry — the lysosome's V-ATPase pumps protons to maintain a steep
gradient. The activity of a typical lysosomal hydrolase is sharply pH-dependent,
peaking near its optimum and falling away on either side; near the acidic side
the activity rises steeply with proton concentration, a saturating response:

```plot
{"title": "Lysosomal hydrolase activity vs proton availability", "xLabel": "relative [H+]", "yLabel": "relative activity", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating activity", "color": "#16a34a"}]}
```

**Next:** the nucleus and how genetic information flows.
