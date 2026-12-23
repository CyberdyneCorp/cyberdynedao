
# Hardy-Weinberg equilibrium

**Population genetics** tracks allele and genotype frequencies. For a locus with
alleles $A$ (frequency $p$) and $a$ (frequency $q = 1-p$), random mating predicts
the **Hardy-Weinberg** genotype frequencies in one generation:

$$p^2 + 2pq + q^2 = 1,$$

with $p^2$ homozygous $AA$, $2pq$ heterozygous $Aa$, and $q^2$ homozygous $aa$.
The frequencies are then stable across generations — *if* the assumptions hold:
no selection, no mutation, no migration, infinite population (no drift), and
random mating.

```mermaid
flowchart LR
  ALLELE["Allele freqs p, q"] --> RAND["Random mating"]
  RAND --> GENO["Genotypes p^2 : 2pq : q^2"]
  GENO --> STABLE["Stable next generation (if assumptions hold)"]
```

HWE is the **null model**: a deviation flags one of these forces at work, or
nonrandom mating. A practical use is estimating carrier frequency for a recessive
disease from incidence: if $q^2$ is the affected fraction, the carrier frequency
$2pq \approx 2q$ for rare alleles is much larger.

Heterozygotes are most abundant at intermediate $p$, peaking at $p = 0.5$ where
$2pq = 0.5$ — and the curve is symmetric:

```plot
{"title": "Heterozygote frequency 2pq vs allele frequency", "xLabel": "allele frequency p (x10)", "yLabel": "2pq", "xRange": [0, 10], "yRange": [0, 0.6], "grid": true, "functions": [{"expr": "2*(x/10)*(1-x/10)", "label": "2pq", "color": "#16a34a"}]}
```

A **chi-square** goodness-of-fit test compares observed genotype counts to the
$p^2:2pq:q^2$ expectation.

**Next:** the forces that move allele frequencies.
