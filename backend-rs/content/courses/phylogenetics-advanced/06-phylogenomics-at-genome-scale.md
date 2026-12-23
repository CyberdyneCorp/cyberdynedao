
# Phylogenomics at genome scale

**Phylogenomics** infers trees from genome-scale data — hundreds to thousands of
loci. More data shrinks *sampling* error, but **systematic** error grows: model
misspecification produces **strongly supported wrong trees**. Bootstrap values
near 100% are routine and no longer informative; the challenge shifts to **bias**.

Key pathologies and remedies:

- **Compositional heterogeneity** (GC bias across lineages) violates stationarity →
  use non-stationary models or recode amino acids (Dayhoff-6).
- **Heterotachy** (rates that shift over time) → covarion or partitioned models.
- **LBA** amplified by long branches → dense taxon sampling, site-heterogeneous
  mixture models (**CAT** in PhyloBayes), removing fast-evolving sites.
- **Orthology/contamination errors** → strict ortholog filtering and gene-tree
  outlier removal.

```mermaid
flowchart LR
  GEN["Genomes / transcriptomes"] --> ORTHO["Ortholog inference"]
  ORTHO --> ALN["Per-gene MSA + trimming"]
  ALN --> GTREE["Gene trees"]
  GTREE --> CONCAT["Concatenation (partitioned ML)"]
  GTREE --> COAL["Coalescent (ASTRAL)"]
  CONCAT --> CMP["Compare + assess conflict"]
  COAL --> CMP
```

Best practice runs **both** concatenation and coalescent analyses and quantifies
gene-wise conflict (gene/site concordance factors in IQ-TREE). Agreement raises
confidence; conflict flags biology (ILS, introgression) or artefact — not a number
to be smoothed over.

**Next:** detecting natural selection from sequences.
