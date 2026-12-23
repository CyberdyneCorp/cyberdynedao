
# CRISPR dependency screens

Genome-wide **CRISPR–Cas9 knockout screens** provide functional, near-causal
evidence: knock out each gene in a pool of cells, then see which knockouts kill
or impair growth. Projects like **DepMap** (Project Achilles) screen hundreds of
cancer cell lines, revealing **genetic dependencies** — genes a given cell line
*needs* to survive — which are prime targets.

Each gene gets a **dependency score** (e.g. CERES/Chronos), corrected for
copy-number and guide efficacy. A strongly negative score means dropout (the gene
is essential); **selective dependencies** — essential in disease cells but not in
normal cells — define a therapeutic window. **Synthetic lethality** (a gene
essential only in a specific mutant background, e.g. *PARP* in *BRCA*-mutant
tumours) is found by contrasting dependency across genotypes.

```mermaid
flowchart LR
  LIB["Genome-wide sgRNA library"] --> POOL["Pooled cell screen"]
  POOL --> SEQ["Sequence guide abundance (t0 vs tN)"]
  SEQ --> LFC["Guide log fold-change (dropout)"]
  LFC --> DEP["Gene dependency score"]
  DEP --> SEL["Selective / synthetic-lethal targets"]
```

Essentiality is read from guide **dropout**: essential-gene guides deplete
exponentially over the screen as those cells fail to proliferate, while neutral
guides hold steady. The separation between the two grows with screen duration.

```plot
{"title": "Guide dropout for an essential gene over time", "xLabel": "screen time (doublings)", "yLabel": "relative guide abundance", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "essential-gene guide", "color": "#dc2626"}]}
```

**Next:** resolving targets at single-cell and spatial scale.
