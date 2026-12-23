
# B-cell responses and the germinal center

When a naive **B cell** binds antigen through its **B-cell receptor** and
receives help from a **Tfh** cell, it can form a **germinal centre (GC)** in a
lymph node follicle — the engine of high-quality antibody.

Two processes act in the GC, both driven by the enzyme **activation-induced
cytidine deaminase (AID)**:

```mermaid
flowchart TB
  GC["Germinal center"] --> SHM["Somatic hypermutation (AID): mutate V regions"]
  SHM --> SEL["Selection: best binders capture antigen and Tfh help survive"]
  SEL --> MAT["Affinity maturation: average Kd falls"]
  GC --> CSR["Class-switch recombination (AID): IgM -> IgG/IgA/IgE"]
  MAT --> PC["Plasma cells: secrete antibody"]
  MAT --> MBC["Memory B cells"]
```

**Somatic hypermutation** randomly mutates the variable region; **selection** by
limited antigen and Tfh help favours higher-affinity variants, so the population
average affinity rises — **affinity maturation**. **Class-switch recombination**
swaps the heavy-chain constant region (IgM to IgG/IgA/IgE) to change effector
function while keeping specificity.

Across rounds of GC selection the mean dissociation constant decays steeply, i.e.
affinity ($1/K_d$) climbs:

```plot
{"title": "Affinity maturation across GC rounds", "xLabel": "selection round", "yLabel": "mean Kd (relative)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "falling Kd = rising affinity", "color": "#dc2626"}]}
```

**Plasma cells** (some long-lived in bone marrow) secrete antibody; **memory B
cells** await re-challenge.

**Next:** consolidate the molecular and quantitative core.
