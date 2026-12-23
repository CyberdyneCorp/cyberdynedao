
# Allostery, signalling and regulation

Metabolism is controlled on multiple timescales. The fastest is **allosteric
regulation**: a small effector binds a site distinct from the active site and
shifts the enzyme between low- and high-activity conformations. Allosteric and
multi-subunit enzymes show **cooperative**, sigmoidal kinetics rather than
hyperbolic — haemoglobin's oxygen binding and phosphofructokinase's response to
ATP and AMP are classic examples, well described by the **Hill equation**
$\theta = [\mathrm{L}]^n / (K + [\mathrm{L}]^n)$.

```plot
{"title": "Cooperative (sigmoidal) binding — Hill model", "xLabel": "ligand concentration (a.u.)", "yLabel": "fractional saturation θ", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "Hill coefficient n=2", "color": "#2563eb"}]}
```

A second layer is **covalent modification**, chiefly reversible
**phosphorylation** by kinases (countered by phosphatases), which flips enzyme
activity on or off within seconds. Hormone signals are amplified through
**second-messenger cascades**: a receptor activates a G-protein, which activates
adenylate cyclase to make cyclic AMP, which activates protein kinase A — each
step multiplying the signal so a few hormone molecules mobilise millions of
glucose units.

```mermaid
flowchart LR
  H["Hormone"] --> R["GPCR receptor"]
  R --> G["G-protein → adenylate cyclase"]
  G --> CAMP["cAMP (second messenger)"]
  CAMP --> PKA["Protein kinase A"]
  PKA --> EFF["Phosphorylates target enzymes — amplified response"]
```

Slowest is **transcriptional control**, changing enzyme amounts over hours.
Together these layers tune flux precisely to demand.

**Next:** what happens when this regulation fails — metabolic disease.
