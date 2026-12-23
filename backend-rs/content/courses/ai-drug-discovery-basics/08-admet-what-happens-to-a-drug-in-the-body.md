# ADMET: what happens to a drug in the body

A potent molecule is useless if the body destroys, blocks or is harmed by it.
**ADMET** captures this: **A**bsorption, **D**istribution, **M**etabolism,
**E**xcretion, **T**oxicity. Late-stage failures are dominated by poor ADMET, so
predicting these early is one of AI's highest-value jobs.

- **Absorption** — does it cross the gut wall? (related to logP, TPSA)
- **Distribution** — does it reach the target tissue, cross the blood-brain barrier?
- **Metabolism** — how fast do liver enzymes (e.g. **CYP3A4**, **CYP2D6**) clear it?
- **Excretion** — kidney/biliary clearance sets the dosing interval
- **Toxicity** — off-target harm, e.g. **hERG** channel block causing cardiac risk

Plasma concentration after a dose typically rises then decays roughly
first-order; clearance sets the decay rate.

```plot
{"title": "Plasma concentration decay (first-order clearance)", "xLabel": "time (h)", "yLabel": "concentration", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "C(t)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  Dose --> A[Absorption]
  A --> D[Distribution]
  D --> M[Metabolism]
  M --> E[Excretion]
  D --> T[Toxicity risk]
```

**Next:** the families of AI tools used across these tasks.
