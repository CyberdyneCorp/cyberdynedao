
# Sequence alphabets and substitution patterns

Scoring is only meaningful if it reflects how sequences actually change. DNA uses
a 4-letter alphabet $\{A, C, G, T\}$; proteins use 20 amino acids. The mutations
between them are **not** equally likely, and good scoring schemes encode that.

In DNA, **transitions** (purine to purine, $A \leftrightarrow G$, or pyrimidine
to pyrimidine, $C \leftrightarrow T$) occur far more often than **transversions**
(purine to pyrimidine). In proteins, swaps between chemically similar residues
are common while drastic changes are rare and often deleterious.

```mermaid
flowchart LR
  MUT["Observed substitutions"] --> TS["Transitions (frequent)"]
  MUT --> TV["Transversions (rare)"]
  TS --> MAT["Scoring matrix"]
  TV --> MAT
  MAT --> ALN["Biologically tuned alignment"]
```

These observed frequencies are turned into **log-odds** scores: a substitution
that happens more than chance scores positive, one that happens less scores
negative. Because rare, drastic mutations are penalised more, the penalty rises
sharply as chemical dissimilarity increases.

```plot
{"title": "Substitution penalty vs chemical dissimilarity", "xLabel": "dissimilarity", "yLabel": "penalty magnitude", "xRange": [0, 5], "yRange": [0, 30], "grid": true, "functions": [{"expr": "exp(x)", "label": "rare swaps cost more", "color": "#dc2626"}]}
```

This is exactly the idea formalised by PAM and BLOSUM matrices in the next
course: the alphabet plus its substitution pattern *is* the scoring model.

**Next:** check your grasp of the fundamentals.
