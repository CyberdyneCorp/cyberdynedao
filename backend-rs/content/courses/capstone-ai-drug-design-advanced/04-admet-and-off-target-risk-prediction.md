# ADMET and off-target risk prediction

A potent binder is worthless if the body destroys it or it is toxic. **ADMET**
— Absorption, Distribution, Metabolism, Excretion, Toxicity — drives most
late-stage failures, so predicting it now, with ML models, protects the project.

Key learned endpoints: solubility and permeability (absorption), blood-brain
barrier penetration (distribution), **CYP** inhibition and metabolic clearance
(metabolism), and toxicity flags — above all **hERG** channel block, a cardiac
liability. Plasma concentration after a dose decays roughly first-order;
clearance sets the dosing interval.

```plot
{"title": "Plasma concentration decay (first-order clearance)", "xLabel": "time (h)", "yLabel": "concentration", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "C(t)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  Cand[Candidate] --> A[Absorption: solubility, permeability]
  Cand --> D[Distribution: BBB]
  Cand --> M[Metabolism: CYP, clearance]
  Cand --> T[Toxicity: hERG, mutagenicity]
  A --> Score[ADMET profile]
  D --> Score
  M --> Score
  T --> Score
```

**Selectivity** matters too: dock or model against off-targets to flag
promiscuity early. ADMET turns a "binds well" candidate into a "could be a
drug" candidate.

**Next:** closing the loop intelligently with active learning.
