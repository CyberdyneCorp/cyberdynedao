
# Forces of evolution: selection, drift and migration

When Hardy-Weinberg assumptions fail, allele frequencies change — evolution. Four
forces dominate.

```mermaid
flowchart TB
  EVO["Allele-frequency change"] --> SEL["Selection (fitness differences)"]
  EVO --> DRIFT["Genetic drift (sampling, small N)"]
  EVO --> MIG["Migration / gene flow"]
  EVO --> MUTF["Mutation (new alleles)"]
```

**Selection** acts on **fitness** ($w$): the relative reproductive success of
each genotype. The **selection coefficient** $s = 1 - w$ measures the
disadvantage of a genotype. Directional selection against a recessive allele
drives its frequency down, but slowly when rare because deleterious alleles hide
in heterozygotes.

**Genetic drift** is random change from finite sampling; its strength scales as
$1/(2N)$, so small populations lose variation fast. The expected heterozygosity
decays each generation by a factor $(1 - 1/(2N))$, an exponential loss:

```plot
{"title": "Loss of heterozygosity by drift (small population)", "xLabel": "generations (relative)", "yLabel": "heterozygosity remaining", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "H_t = H_0 (1-1/2N)^t", "color": "#dc2626"}]}
```

**Migration** (gene flow) homogenises populations, opposing the differentiation
caused by drift and local selection. **Balancing selection** — as in
**heterozygote advantage** at the sickle-cell locus, where $HbA/HbS$ resists
malaria — maintains polymorphism rather than fixing one allele.

**Next:** measuring traits set by many genes.
