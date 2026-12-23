
# Solubility and precipitation

A sparingly soluble salt in water sits at equilibrium with its dissolved ions,
described by the **solubility product** $K_{sp}$. For
$\text{M}_a\text{X}_b(s) \rightleftharpoons a\,\text{M}^{n+} + b\,\text{X}^{m-}$:

$$K_{sp} = [\text{M}^{n+}]^a[\text{X}^{m-}]^b$$

Comparing the **ion product** $Q$ to $K_{sp}$ predicts precipitation: $Q > K_{sp}$
means a solid forms, $Q < K_{sp}$ means it keeps dissolving.

```mermaid
flowchart LR
  S["ionic solid"] -->|dissolve| IONS["dissolved ions"]
  IONS -->|Q > Ksp| PPT["precipitate forms"]
  IONS -->|Q < Ksp| DISS["stays dissolved"]
```

The **common-ion effect** suppresses solubility: adding an ion already in the
equilibrium shifts it back toward the solid. As the added common-ion
concentration grows, molar solubility falls sharply:

```plot
{"title": "Common-ion effect: solubility vs added common ion", "xLabel": "added common-ion concentration (arb.)", "yLabel": "molar solubility", "xRange": [0.1, 5], "yRange": [0, 5], "grid": true, "functions": [{"expr": "1/x", "label": "solubility ~ 1/[ion]", "color": "#16a34a"}]}
```

Selective precipitation, complex-ion formation and pH all tune solubility —
central to qualitative analysis and to keeping metals in or out of solution.

**Next:** test the quantitative core.
