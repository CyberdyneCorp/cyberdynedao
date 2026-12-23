
# Detecting selection with dN/dS

Phylogenies let us read the *mode* of selection acting on protein-coding genes by
comparing two substitution rates: **dN**, nonsynonymous (amino-acid-changing)
substitutions per nonsynonymous site, and **dS**, synonymous (silent) per
synonymous site. Their ratio $\omega = dN/dS$ has a clear interpretation:

- $\omega < 1$ — **purifying (negative) selection**, the common case (most amino
  acids are constrained).
- $\omega = 1$ — neutral evolution at the protein level.
- $\omega > 1$ — **positive (diversifying) selection**, the signature of adaptation
  (immune genes, host–pathogen arms races).

```plot
{"title": "Interpreting the dN/dS ratio omega", "xLabel": "omega = dN/dS", "yLabel": "relative log-likelihood under positive selection", "xRange": [0, 3], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-1)*4))", "label": "evidence for positive selection", "color": "#dc2626"}]}
```

Averaging $\omega$ over a whole gene and all branches usually hides selection,
which is episodic and site-specific. **Codon models** in **PAML (codeml)** and
**HyPhy** allow $\omega$ to vary among **sites** (M1a/M2a, M7/M8), among
**branches** (branch models), or both (**branch-site** tests), using likelihood-
ratio tests to detect positively selected lineages or residues.

```mermaid
flowchart LR
  ALN["Codon alignment + tree"] --> NULL["Null model (no omega>1)"]
  ALN --> ALT["Alt model (allows omega>1)"]
  NULL --> LRT["Likelihood-ratio test"]
  ALT --> LRT
  LRT --> SEL["Positively selected sites/branches"]
```

**Next:** machine learning for phylogenetic inference.
