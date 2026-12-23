
# Colocalisation and Mendelian randomization

A GWAS locus overlapping an eQTL does not prove they share a causal variant —
they could be two distinct signals in linkage disequilibrium. **Colocalisation**
(e.g. **coloc**) computes the posterior probability that the trait and the gene's
expression are driven by the *same* variant, giving a principled hand-off from
locus to gene.

To estimate the *causal effect* of a target's activity on disease, we use
**Mendelian randomization (MR)**. Genetic variants act as **instrumental
variables**: because alleles are randomised at conception, they mimic a lifelong
randomized trial. If a variant raises a biomarker (or a target's expression) and
correspondingly changes disease risk, that supports a causal link.

```mermaid
flowchart LR
  IV["Genetic instrument (SNP)"] --> EXP["Exposure: target activity"]
  EXP --> OUT["Outcome: disease risk"]
  IV -. must NOT bypass exposure .-> OUT
  CONF["Confounders"] -. blocked by randomisation .-> EXP
```

The simplest MR estimate is a ratio (Wald) of the SNP–outcome to the SNP–exposure
effect; with many instruments, **inverse-variance weighting (IVW)** combines them,
and **MR-Egger** tests for pleiotropy (an instrument affecting the outcome through
a path other than the exposure — the key threat to validity). The MR causal
estimate scales linearly: the slope of outcome effect against exposure effect
across instruments *is* the causal estimate.

```plot
{"title": "MR: SNP-outcome vs SNP-exposure effects (slope = causal estimate)", "xLabel": "SNP effect on exposure (target activity)", "yLabel": "SNP effect on outcome (disease)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "0.8*x", "label": "IVW causal slope", "color": "#2563eb"}]}
```

**Next:** is the target druggable?
