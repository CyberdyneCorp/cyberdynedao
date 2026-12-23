
# Evolutionary medicine and antibiotic resistance

**Evolutionary medicine** applies selection thinking to health: pathogens evolve
within and between hosts, and our own bodies bear evolutionary trade-offs.
Antibiotic resistance is the clearest, most urgent case — a real-time experiment
in natural selection driven by the strong selective pressure of the drug.

```mermaid
flowchart LR
  POP["Bacterial population (variation)"] --> DRUG["Antibiotic applied"]
  DRUG --> KILL["Susceptible cells die"]
  DRUG --> SURV["Resistant mutants survive"]
  SURV --> GROW["Resistant clone expands"]
  GROW --> HGT["Horizontal gene transfer spreads resistance"]
```

Resistance arises by mutation (target alteration, efflux pumps, enzymatic
inactivation such as beta-lactamases) and spreads by **horizontal gene transfer**
on plasmids. Clinical strategy is shaped by evolution: complete dosing to clear
intermediate variants, **combination therapy** to make simultaneous resistance
improbable, and **cycling** to exploit fitness costs of resistance. Under a fixed
selection coefficient, the resistant fraction follows logistic sweep kinetics —
slow, then explosive, then saturating — which is why monitoring early matters.

```plot
{"title": "Rise of a resistant strain under antibiotic selection", "xLabel": "time (generations)", "yLabel": "fraction resistant", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "resistant fraction", "color": "#dc2626"}]}
```

**Next:** machine learning for evolution and ecology.
