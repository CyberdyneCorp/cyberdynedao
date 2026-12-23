
# RNA: types and differences from DNA

**Ribonucleic acid (RNA)** is chemically close to DNA but with three key
differences: it uses **ribose** (a 2'-OH sugar) instead of deoxyribose, it
substitutes **uracil (U)** for thymine, and it is usually **single-stranded**.
The extra 2'-hydroxyl makes RNA more reactive and less stable — useful for a
short-lived working copy of the genome.

RNA comes in functional classes:

| RNA | Role |
|-----|------|
| mRNA | messenger; carries the coding sequence to ribosomes |
| tRNA | adaptor; matches codons to amino acids |
| rRNA | structural and catalytic core of the ribosome |
| miRNA / siRNA | regulatory; silence target mRNAs |

```mermaid
flowchart TB
  RNA["RNA"] --> CODING["Coding: mRNA"]
  RNA --> NONCODING["Non-coding RNA"]
  NONCODING --> TRNA["tRNA (adaptor)"]
  NONCODING --> RRNA["rRNA (ribosome)"]
  NONCODING --> REG["miRNA / siRNA / lncRNA"]
```

The single-stranded, reactive nature of RNA means it degrades faster than DNA.
A typical mRNA decays with **first-order kinetics**, $m(t) = m_0 e^{-k t}$, so a
cell can rapidly change which proteins it makes:

```plot
{"title": "First-order RNA decay", "xLabel": "time (relative)", "yLabel": "RNA level", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "m(t) = m0 e^{-kt}", "color": "#dc2626"}]}
```

**Next:** the rule that links DNA, RNA and protein.
