
# Ecology: the stage for selection

**Ecology** studies how organisms interact with each other and their environment.
It supplies the selective pressures that drive evolution, and evolution shapes
the players in ecology — the two are inseparable.

The hierarchy runs from **individual** to **population** (same species, one area),
**community** (all interacting species), **ecosystem** (community plus abiotic
environment), to **biosphere**. Each organism occupies an **ecological niche**:
the sum of resources and conditions it uses and tolerates.

```mermaid
flowchart TB
  IND["Individual"] --> POP["Population (one species)"]
  POP --> COM["Community (many species)"]
  COM --> ECO["Ecosystem (+ abiotic)"]
  ECO --> BIO["Biosphere"]
```

Interactions among species are the raw selective forces: **competition** (−/−),
**predation** and **parasitism** (+/−), **mutualism** (+/+) and **commensalism**
(+/0). A population growing in a finite environment cannot expand forever —
resources, predators and disease impose a **carrying capacity** ($K$). Growth is
fast when rare and slows as the population approaches $K$, the classic logistic
saturation seen everywhere in ecology.

```plot
{"title": "Logistic population growth toward carrying capacity", "xLabel": "time", "yLabel": "population size", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "N / K", "color": "#16a34a"}]}
```

**Next:** test your grasp of variation, selection and ecology.
