
# Structure-based and generative design

The payoff of a good model is **design**: using 3D structure to find or invent
molecules that bind a target. This spans classical **structure-based drug design
(SBDD)** and a new wave of **generative AI**.

In SBDD, **molecular docking** (AutoDock Vina, Glide, GOLD) poses candidate ligands in
a binding pocket and scores them; **virtual screening** ranks large libraries;
**pharmacophore** models abstract the required interaction features; and **free-energy
perturbation (FEP)** computes accurate relative binding affinities for lead
optimization. Generative methods now design from scratch: **RFdiffusion** and protein
**diffusion models** generate novel backbones, **ProteinMPNN** designs sequences to fit
a backbone, and ligand generators propose new chemotypes — all validated by docking,
MD and, ultimately, experiment. The honest loop is **design → model → simulate →
validate → make → test**.

```mermaid
flowchart LR
  TARGET["Target structure / pocket"] --> DOCK["Docking + virtual screening"]
  TARGET --> GEN["Generative design"]
  GEN --> RFD["RFdiffusion (backbone)"]
  GEN --> MPNN["ProteinMPNN (sequence)"]
  DOCK --> FEP["FEP affinity refinement"]
  RFD --> VAL["Model + MD + experiment"]
  MPNN --> VAL
  FEP --> VAL
```

Docking score is only a rough proxy for affinity, but stronger predicted binding
generally raises the chance a candidate is a true hit — a dose-response-like enrichment
that saturates:

```plot
{"title": "Hit probability vs predicted binding (stylised)", "xLabel": "predicted binding strength", "yLabel": "probability of true hit", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "enrichment with stronger score", "color": "#16a34a"}]}
```

**Next:** test your grasp of homology, AI prediction and design.
