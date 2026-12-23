
# Computational and AI methods in immunology

**Computational immunology** predicts what the immune system will see and target.
**Epitope prediction** estimates which peptides a given **HLA allele** presents:
tools like **NetMHCpan** and **MHCflurry** are neural networks trained on mass-
spectrometry-eluted ligands and binding-affinity data, scoring peptide-MHC pairs
to prioritise vaccine and neoantigen candidates.

```mermaid
flowchart LR
  PROT["Pathogen / tumor proteome"] --> FRAG["In-silico peptide fragments"]
  FRAG --> NN["NetMHCpan / MHCflurry: peptide-HLA binding"]
  NN --> RANK["Rank epitopes by predicted presentation"]
  RANK --> STR["AlphaFold / docking: antibody-antigen structure"]
  STR --> DES["Design vaccine / antibody candidates"]
```

For **structure**, **AlphaFold2/3** predict antibody and antigen folds and, with
docking, antibody-antigen interfaces, accelerating **rational antibody design**
and epitope mapping. **Protein language models** (ESM) and generative models now
propose novel binders. Repertoire ML classifies **disease state from TCR/BCR
sequences**.

A classifier's quality is read from its **ROC curve** and the area under it
(AUC); a useful predictor bows toward the top-left, far above the diagonal of
random guessing:

```plot
{"title": "ROC curve of an epitope classifier", "xLabel": "false positive rate", "yLabel": "true positive rate", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "good classifier (AUC > 0.5)", "color": "#16a34a"}, {"expr": "x", "label": "random (AUC = 0.5)", "color": "#dc2626"}]}
```

These methods compress experiments from years to days but still require wet-lab
validation — predicted binders must be confirmed by SPR and functional assays.

**Next:** consolidate the applied and computational frontier.
