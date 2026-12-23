
# Mutation: types, rates and consequences

**Mutation** is any heritable change in DNA sequence — the ultimate source of
new alleles. Mutations are classified by scale and effect.

```mermaid
flowchart TB
  MUT["Mutation"] --> POINT["Point: substitution / indel"]
  MUT --> CHROM["Chromosomal: deletion, duplication, inversion, translocation"]
  POINT --> SYN["Silent (synonymous)"]
  POINT --> MIS["Missense"]
  POINT --> NON["Nonsense (stop)"]
  POINT --> FS["Frameshift (indel not x3)"]
```

A **point mutation** swaps one base; **transitions** (purine<->purine) outnumber
**transversions**. In a coding region the consequence depends on the genetic
code's redundancy: **synonymous** (no amino-acid change), **missense** (one
residue changed), **nonsense** (premature stop), or **frameshift** (an indel
not a multiple of three, scrambling all downstream codons).

Mutations accumulate over time. Under a constant per-generation rate $\mu$, the
expected number of new mutations grows linearly, while the probability that a
given site is still unmutated decays exponentially as $e^{-\mu t}$:

```plot
{"title": "Probability a site remains unmutated over time", "xLabel": "generations (relative)", "yLabel": "P(no mutation)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "P = e^{-mu t}", "color": "#dc2626"}]}
```

Human germline rates are about $10^{-8}$ per base per generation. Mutations arise
from replication errors, deamination, oxidation and radiation; **DNA repair**
(mismatch repair, base/nucleotide excision) keeps rates low, and its failure
drives mutator phenotypes and cancer.

**Next:** describing allele frequencies in whole populations.
