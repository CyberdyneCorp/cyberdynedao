
# Reaction mechanisms and arrow pushing

A **mechanism** is the step-by-step account of bond making and breaking. The
universal grammar is the **curved arrow**: a full-headed arrow moves an electron
*pair* from a source of high electron density (lone pair or bond) to an electron
sink. Nucleophiles (Nu, electron-rich) attack electrophiles (E⁺, electron-poor).

Bonds break **heterolytically** (both electrons to one atom → ions) or
**homolytically** (one electron each → radicals, shown with single-barbed
arrows). Reactive intermediates include carbocations (stabilized by
hyperconjugation/resonance: 3° > 2° > 1°), carbanions, and radicals.

Energy diagrams summarize the path. A **transition state** sits at each energy
maximum; an **intermediate** sits in a local minimum. The activation energy
$E_a$ controls rate via Arrhenius, $k = A\,e^{-E_a/RT}$, so rate falls steeply as
$E_a$ rises:

```plot
{"title": "Arrhenius: rate constant vs activation energy", "xLabel": "Ea (relative)", "yLabel": "relative rate k", "xRange": [0, 8], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "k ∝ exp(-Ea/RT)", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  R["Reactants"] --> TS1["Transition state 1"]
  TS1 --> I["Intermediate (carbocation)"]
  I --> TS2["Transition state 2"]
  TS2 --> P["Products"]
```

**Next:** the substitution/elimination battleground.
