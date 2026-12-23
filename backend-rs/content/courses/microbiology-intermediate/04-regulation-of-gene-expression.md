
# Regulation of gene expression

Bacteria tune their proteome to the environment, mostly at **transcription
initiation**. The classic model is the **lac operon**: a cluster of genes for
lactose use under one promoter, controlled by a repressor and an activator.

```mermaid
flowchart LR
  REP["LacI repressor"] -->|no lactose| BLOCK["Blocks operator -> off"]
  IND["Allolactose (inducer)"] -->|binds LacI| ON["Operon ON"]
  GLU["Glucose low -> cAMP high"] --> CAP["CAP-cAMP activates"]
  CAP --> ON
```

Two logics combine: **negative control** (LacI repressor blocks the operator
until the inducer allolactose binds it) and **positive control** (CAP-cAMP
boosts transcription only when glucose is scarce). The result is
**catabolite repression** — glucose is used preferentially.

Beyond operons, bacteria use **sigma factors** to switch whole regulons (e.g.
heat-shock, sporulation), **two-component systems** (a sensor kinase plus a
response regulator) for signal transduction, **riboswitches** that sense
metabolites in the mRNA itself, and **quorum sensing** to count their own
density. Quorum-regulated genes switch on sharply above a threshold cell
density — a cooperative, sigmoidal response:

```plot
{"title": "Quorum-sensing response vs cell density", "xLabel": "autoinducer (relative)", "yLabel": "fraction of cells activated", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(4/x)^4)", "label": "cooperative switch", "color": "#dc2626"}]}
```

**Next:** how genes move and change.
