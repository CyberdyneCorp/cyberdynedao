
# Lead optimization strategy

**Lead optimization** is the iterative refinement of a validated lead into a
preclinical candidate, balancing many objectives at once: potency, selectivity,
ADME, safety, solubility and synthesizability. No single property wins — the goal
is a **multi-parameter optimization (MPO)** sweet spot.

The engine is the **design–make–test–analyze (DMTA)** cycle: propose analogues
(now often with computational scoring), synthesize them, assay potency and ADME,
then feed results back into the next design round. Each turn tightens the SAR and
fills the **property profile**.

Key strategies:

- **Selectivity** — design out off-target activity (e.g. against related kinases
  or the hERG channel that causes cardiotoxicity).
- **Metabolic stabilization** — block soft spots (fluorination, deuteration,
  ring fusion) identified by metabolite ID.
- **Solubility/permeability balance** — add polarity or break planarity to lift
  solubility without killing permeability.

Because each DMTA cycle yields diminishing but compounding gains, the candidate's
overall quality score rises toward a plateau as cycles accumulate:

```plot
{"title": "Candidate quality improves and plateaus over DMTA cycles", "xLabel": "DMTA cycle number", "yLabel": "multi-parameter score", "xRange": [0, 12], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1-exp(-0.35*x)", "label": "MPO score", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  DES["Design (MPO + modeling)"] --> MAKE["Make (synthesis)"]
  MAKE --> TEST["Test (potency + ADME + safety)"]
  TEST --> ANAL["Analyze (SAR update)"]
  ANAL --> DES
  ANAL --> CAND["Preclinical candidate"]
```

**Next:** check your understanding of SAR, kinetics and optimization.
