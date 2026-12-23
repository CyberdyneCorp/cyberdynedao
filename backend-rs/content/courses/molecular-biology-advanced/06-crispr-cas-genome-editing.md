
# CRISPR-Cas genome editing

**CRISPR-Cas** repurposes a bacterial adaptive immune system for programmable
genome editing. A **guide RNA (gRNA)** directs the **Cas9** nuclease to a
20-nucleotide target adjacent to a **PAM** (e.g. NGG), where Cas9 makes a
**double-strand break**. Repair determines the outcome.

```mermaid
flowchart LR
  GRNA["Guide RNA"] --> CAS9["Cas9 + PAM recognition"]
  CAS9 --> DSB["Double-strand break"]
  DSB --> NHEJ["NHEJ -> indels (knockout)"]
  DSB --> HDR["HDR + donor -> precise knock-in"]
```

Beyond cutting, the toolbox has grown: **CRISPRi/a** (catalytically dead dCas9
fused to repressors/activators) tunes expression; **base editors** convert one
base to another without a double-strand break; and **prime editing** writes
small edits using a reverse transcriptase and an extended **pegRNA**.

A central practical concern is **specificity**: gRNAs can cut **off-target**
sites with mismatches. Cleavage efficiency falls steeply as the number of guide-
target mismatches grows, which is what makes high-fidelity design possible:

```plot
{"title": "Cas9 cleavage vs guide-target mismatches", "xLabel": "number of mismatches", "yLabel": "relative cleavage efficiency", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.8*x)", "label": "off-target falloff", "color": "#dc2626"}]}
```

Machine-learning models (e.g. for on-/off-target scoring) now help design guides
that maximise on-target activity while minimising off-target risk.

**Next:** reading genomes at scale.
