
# Reactions and balancing equations

A chemical equation is balanced when each element has equal atoms on both sides —
demanded by **conservation of mass**. You adjust **coefficients** (never
subscripts, which would change the substance).

Common reaction classes:

```mermaid
flowchart TB
  R["Reaction types"] --> COMB["Combination A + B -> AB"]
  R --> DECOMP["Decomposition AB -> A + B"]
  R --> DISP["Single displacement"]
  R --> META["Double displacement / precipitation"]
  R --> COMBUST["Combustion (with O2)"]
  R --> REDOX["Redox (electron transfer)"]
```

**Redox** reactions exchange electrons; **oxidation** is loss, **reduction** is
gain (LEO–GER). Track **oxidation states** to identify what is oxidised and
reduced, then balance electrons (often via half-reactions in acid or base).

For combustion of methane:

$$\text{CH}_4 + 2\,\text{O}_2 \rightarrow \text{CO}_2 + 2\,\text{H}_2\text{O}$$

Oxygen demand scales with fuel burned; for a general hydrocarbon the required
O$_2$ rises steeply with carbon number:

```plot
{"title": "O2 needed to burn a saturated hydrocarbon CnH(2n+2)", "xLabel": "carbon number n", "yLabel": "moles O2 per mole fuel", "xRange": [1, 8], "yRange": [0, 14], "grid": true, "functions": [{"expr": "(3*x+1)/2", "label": "(3n+1)/2", "color": "#dc2626"}]}
```

**Next:** how matter is held together in its physical states.
