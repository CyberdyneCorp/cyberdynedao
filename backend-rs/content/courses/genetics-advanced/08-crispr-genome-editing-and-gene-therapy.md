
# CRISPR genome editing and gene therapy

**CRISPR-Cas9** programs a nuclease with a **guide RNA** to cut a chosen genomic
site; cellular repair then edits it. **Non-homologous end joining (NHEJ)**
produces indels that knock out a gene, while **homology-directed repair (HDR)**
with a template installs a precise edit.

```mermaid
flowchart LR
  GRNA["Guide RNA + Cas9"] --> CUT["Double-strand break at target"]
  CUT --> NHEJ["NHEJ -> indels (knockout)"]
  CUT --> HDR["HDR + template -> precise edit"]
  GRNA --> BASE["Base / prime editing (no DSB)"]
```

Newer tools avoid double-strand breaks: **base editors** chemically convert one
base to another, and **prime editors** ("search-and-replace") write new sequence
via a reverse transcriptase fused to a nicking Cas9. **Off-target** cutting is
the main safety concern, mitigated by high-fidelity Cas variants and careful
guide design.

**Gene therapy** delivers or corrects genes — **AAV** and lentiviral vectors,
or ex vivo edited cells. Approved successes include **CAR-T** cancer therapy and
**Casgevy**, a CRISPR therapy for sickle-cell disease. Editing efficiency rises
with vector dose but saturates as target cells are exhausted, while off-target
risk keeps climbing — the therapeutic-window trade-off:

```plot
{"title": "On-target editing efficiency vs delivered dose", "xLabel": "vector dose (relative)", "yLabel": "fraction of cells edited", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "editing efficiency", "color": "#2563eb"}]}
```

**Next:** predicting variant effects with machine learning.
