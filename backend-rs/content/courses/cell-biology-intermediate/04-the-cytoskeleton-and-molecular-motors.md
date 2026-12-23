
# The cytoskeleton and molecular motors

The **cytoskeleton** is a dynamic polymer scaffold giving cells shape, mechanics
and the rails for transport. Three filament systems:

| Filament | Subunit | Diameter | Roles |
|----------|---------|----------|-------|
| Microfilaments | actin (G-actin) | ~7 nm | shape, migration, cytokinesis |
| Intermediate filaments | keratin, lamin, vimentin | ~10 nm | tensile strength |
| Microtubules | alpha/beta tubulin | ~25 nm | tracks, spindle, cilia |

Microtubules are **polar** (plus/minus ends) and exhibit **dynamic
instability**: stochastic switching between growth and catastrophic shrinkage,
governed by GTP hydrolysis on beta-tubulin.

```mermaid
flowchart LR
  MINUS["Minus end (centrosome)"] --- MT["Microtubule"] --- PLUS["Plus end"]
  KIN["Kinesin -> plus end"] --> PLUS
  DYN["Dynein -> minus end"] --> MINUS
```

**Motor proteins** convert ATP hydrolysis into directed steps: **kinesin** and
**dynein** walk microtubules (anterograde and retrograde), **myosin** walks
actin. Motor velocity rises with ATP concentration and saturates as the
ATPase cycle becomes rate-limiting — again hyperbolic:

```plot
{"title": "Motor stepping velocity vs ATP", "xLabel": "[ATP] (relative)", "yLabel": "velocity", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(1+x)", "label": "v = Vmax[ATP]/(Km+[ATP])", "color": "#dc2626"}]}
```

**Next:** how cells receive and amplify signals.
