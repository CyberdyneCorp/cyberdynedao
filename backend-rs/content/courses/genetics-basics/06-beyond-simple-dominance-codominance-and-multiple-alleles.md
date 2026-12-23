
# Beyond simple dominance: codominance and multiple alleles

Real traits often break the clean dominant/recessive dichotomy.

- **Incomplete dominance**: the heterozygote is intermediate (red x white
  snapdragons -> pink). Neither allele fully masks the other, giving a **1:2:1**
  phenotypic ratio that matches the genotype ratio.
- **Codominance**: both alleles are expressed fully and simultaneously, as in
  the **AB blood type**, where A and B antigens both appear.
- **Multiple alleles**: a gene can have more than two variants in a population.
  The **ABO** locus has alleles $I^A$, $I^B$ and $i$; A and B are codominant and
  both dominant over $i$.

```mermaid
flowchart TB
  ABO["ABO gene"] --> IA["I^A -> A antigen"]
  ABO --> IB["I^B -> B antigen"]
  ABO --> i["i -> no antigen"]
  IA --> AB["I^A I^B = type AB (codominant)"]
  IB --> AB
```

Other complications: **pleiotropy** (one gene affecting many traits),
**epistasis** (one gene masking another), and **polygenic** traits set by many
genes. With $k$ additive loci each adding a small effect, the phenotype
distribution approaches a smooth bell curve — a continuous, not discrete, trait:

```plot
{"title": "Polygenic trait approaches a normal distribution", "xLabel": "trait value", "yLabel": "frequency", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-((x-5)^2)/2)", "label": "phenotype density", "color": "#16a34a"}]}
```

**Next:** the cell division that makes inheritance possible.
