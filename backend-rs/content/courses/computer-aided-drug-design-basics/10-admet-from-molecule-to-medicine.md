
# ADMET: from molecule to medicine

A drug's fate in the body is summarised by **ADMET**: **A**bsorption,
**D**istribution, **M**etabolism, **E**xcretion and **T**oxicity. Poor ADMET,
not lack of potency, historically caused most clinical failures, so modern CADD
predicts these properties early.

**Absorption** depends on solubility and permeability (recall Lipinski).
**Distribution** is shaped by plasma-protein binding and the volume of
distribution. **Metabolism** is dominated by liver **cytochrome P450** enzymes
(CYP3A4, CYP2D6); their action both clears drugs and can create reactive
metabolites or drug-drug interactions. **Excretion** (renal/biliary) sets the
**half-life** $t_{1/2}$. **Toxicity** screens include hERG channel block
(cardiac risk), mutagenicity (Ames) and hepatotoxicity.

```mermaid
flowchart LR
  DOSE["Dose"] --> ABS["Absorption"]
  ABS --> DIST["Distribution"]
  DIST --> MET["Metabolism (CYP450)"]
  MET --> EXC["Excretion"]
  DIST --> TOX["Toxicity screens"]
```

Plasma concentration after a dose typically falls by **first-order
elimination**, $C(t) = C_0 e^{-k_e t}$, with half-life $t_{1/2} = \ln 2 / k_e$:

```plot
{"title": "Plasma drug concentration over time", "xLabel": "time (half-lives)", "yLabel": "concentration / C0", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "first-order decay", "color": "#dc2626"}]}
```

**Next:** test your grasp of the CADD fundamentals.
