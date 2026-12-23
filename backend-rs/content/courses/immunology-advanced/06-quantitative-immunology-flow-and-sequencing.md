
# Quantitative immunology: flow and sequencing

Modern immunology is measurement-driven. **Flow cytometry** streams cells past
lasers; fluorophore-tagged antibodies report surface and intracellular markers,
**immunophenotyping** populations (CD3, CD4, CD8, CD19) and sorting them
(**FACS**). **Mass cytometry (CyTOF)** swaps fluorophores for metal isotopes to
read ~40 parameters at once.

```mermaid
flowchart LR
  CELLS["Cell suspension + labeled antibodies"] --> FLOW["Flow cytometer: lasers + detectors"]
  FLOW --> GATE["Gating on scatter + markers"]
  GATE --> POP["Quantified populations / FACS sort"]
  POP --> SC["scRNA-seq + TCR/BCR repertoire-seq"]
  SC --> CLON["Clonotype + transcriptome per cell"]
```

**Single-cell RNA-seq** with paired **TCR/BCR repertoire sequencing** links each
cell's transcriptional state to its exact receptor sequence, revealing clonal
expansion and differentiation trajectories. **ELISPOT** counts cytokine-secreting
cells; **tetramer** staining quantifies antigen-specific T cells directly.

Repertoire diversity is summarised with ecology indices, e.g. **Shannon entropy**
$H = -\sum_i p_i \log p_i$, which falls as a response becomes **clonally
focused**. As one clone dominates (its fraction $p$ rises), the per-clone entropy
contribution behaves non-monotonically — but overall diversity collapses with
expansion, here shown as decaying effective diversity over a response:

```plot
{"title": "Repertoire diversity collapses with focusing", "xLabel": "days into response", "yLabel": "effective diversity (relative)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "diversity decay", "color": "#2563eb"}]}
```

**Next:** computational and AI methods that predict immunity.
