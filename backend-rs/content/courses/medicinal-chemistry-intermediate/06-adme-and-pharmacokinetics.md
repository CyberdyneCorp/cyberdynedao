
# ADME and pharmacokinetics

A drug must survive a hostile journey. **ADME** describes its fate:

- **Absorption** — crossing the gut wall; depends on solubility, permeability
  (Caco-2, PAMPA assays) and first-pass metabolism. **Bioavailability (F)** is
  the fraction reaching systemic circulation.
- **Distribution** — partitioning into tissues; the **volume of distribution**
  $V_d$ and plasma-protein binding control free (active) concentration.
- **Metabolism** — chiefly hepatic **cytochrome P450** oxidation (CYP3A4, CYP2D6,
  CYP2C9) in **Phase I**, then **Phase II** conjugation (glucuronidation,
  sulfation) to water-soluble, excretable metabolites. CYP inhibition/induction
  drives **drug–drug interactions**.
- **Excretion** — renal and biliary clearance.

Pharmacokinetics models the resulting concentration–time curve. After an IV dose,
plasma concentration usually declines by **first-order elimination**,
$C(t) = C_0 e^{-k_e t}$, with **half-life** $t_{1/2} = \ln 2 / k_e$ and
**clearance** $CL = k_e V_d$. The exponential decay sets dosing intervals:

```plot
{"title": "First-order plasma decay after a dose", "xLabel": "time (half-lives)", "yLabel": "plasma concentration (fraction)", "xRange": [0, 8], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.69*x)", "label": "C(t) = C0 exp(-ke t)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  DOSE["Oral dose"] --> A["Absorption (F)"]
  A --> DIST["Distribution (Vd, protein binding)"]
  DIST --> MET["Metabolism (CYP450, Phase I/II)"]
  MET --> EXC["Excretion (renal/biliary)"]
```

**Next:** the efficiency metrics that keep optimization honest.
