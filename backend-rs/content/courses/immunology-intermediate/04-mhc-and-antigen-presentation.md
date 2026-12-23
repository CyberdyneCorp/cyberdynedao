
# MHC and antigen presentation

T cells do not recognise free antigen; they read **peptides displayed on Major
Histocompatibility Complex (MHC)** molecules. Two classes channel two sources of
antigen:

```mermaid
flowchart TB
  ENDO["Cytosolic/viral proteins"] --> PROT["Proteasome degrades"]
  PROT --> TAP["TAP transports peptides to ER"]
  TAP --> MHC1["Loaded on MHC class I"]
  MHC1 --> CD8["Presented to CD8+ T cells (all nucleated cells)"]
  EXO["Extracellular proteins"] --> ENDOC["Endocytosis / phagocytosis"]
  ENDOC --> LYSO["Endolysosomal degradation"]
  LYSO --> MHC2["Loaded on MHC class II (cleared by invariant chain)"]
  MHC2 --> CD4["Presented to CD4+ T cells (professional APCs)"]
```

**MHC-I** (HLA-A/B/C in humans) presents ~8–10-mer peptides from the cytosol to
**CD8+ cytotoxic T cells**; **MHC-II** (HLA-DR/DP/DQ) presents longer ~13–25-mer
peptides from endosomes to **CD4+ helper T cells**. MHC is the most
**polymorphic** locus in the genome, broadening the peptides a population can
present. **Dendritic cells** also use **cross-presentation** to load
extracellular antigen onto MHC-I.

Peptide binding to a given MHC allele is selective; binding probability rises
sigmoidally with the predicted binding score, the basis of epitope prediction
covered later:

```plot
{"title": "Peptide-MHC binding probability vs score", "xLabel": "binding score (relative)", "yLabel": "P(binds)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "sigmoidal threshold", "color": "#16a34a"}]}
```

**Next:** what happens when a T cell engages peptide-MHC.
