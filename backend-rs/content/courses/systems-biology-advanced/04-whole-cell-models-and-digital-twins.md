
# Whole-cell models and digital twins

A **whole-cell model** simulates *every* known molecular function of a cell at
once. The landmark 2012 model of *Mycoplasma genitalium* (Karr et al.) coupled
28 sub-models — metabolism, transcription, replication, division — each with its
own formalism (FBA for metabolism, ODEs and stochastic processes elsewhere),
synchronised every time step. It predicted phenotypes, including the effect of
single-gene knockouts, from genotype.

This **multi-scale, hybrid** approach is the basis of biological **digital
twins**: a continuously updated computational replica of a specific cell,
tissue or patient, fed by live data and used to predict interventions. Building
them requires **parameter estimation** (fitting many constants to data) and
careful **identifiability** and **uncertainty quantification**.

```mermaid
flowchart TB
  META["Metabolism (FBA)"] --> SYNC["Time-step synchronisation"]
  TXN["Transcription (stochastic)"] --> SYNC
  REP["Replication (ODE)"] --> SYNC
  DIV["Division"] --> SYNC
  SYNC --> PHEN["Predicted phenotype"]
```

Calibrating such a model reduces prediction error as more data are assimilated,
with diminishing returns — the classic error-versus-data curve:

```plot
{"title": "Model prediction error vs assimilated data", "xLabel": "data assimilated", "yLabel": "prediction error", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "prediction error", "color": "#dc2626"}]}
```

**Next:** designing circuits rather than just describing them.
