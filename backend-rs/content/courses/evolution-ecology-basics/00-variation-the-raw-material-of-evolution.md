
# Variation: the raw material of evolution

Evolution acts only on **heritable variation**. Individuals in a population
differ in **phenotype** (observable traits) because they differ in **genotype**
(DNA sequence) and in environment. Only the genetic component is passed on, so
only it can fuel long-term change.

The ultimate source of new variation is **mutation**: errors in DNA replication,
plus damage from radiation and chemicals. Most point mutations are neutral or
mildly deleterious; rarely one is beneficial. **Recombination** during meiosis
then shuffles existing alleles into new combinations, and **gene flow** imports
alleles from other populations.

```mermaid
flowchart LR
  MUT["Mutation (new alleles)"] --> POOL["Gene pool: allele frequencies"]
  REC["Recombination (new combinations)"] --> POOL
  FLOW["Gene flow (migration)"] --> POOL
  POOL --> PHEN["Phenotypic variation"]
```

Many traits are **quantitative** — height, beak depth, growth rate — controlled
by many genes plus environment, and so are roughly normally distributed in a
population. The spread of that distribution, the **variance**, is what selection
has to work with: no variance, no response.

```plot
{"title": "Normal distribution of a quantitative trait", "xLabel": "trait value (standardized)", "yLabel": "frequency", "xRange": [-4, 4], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "exp(-(x*x)/2)/sqrt(2*3.14159)", "label": "trait frequency", "color": "#2563eb"}]}
```

**Next:** how natural selection turns variation into adaptation.
