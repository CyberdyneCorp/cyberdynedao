
# Hardy-Weinberg equilibrium

The **Hardy-Weinberg (HW) principle** is the null model of population genetics.
For one locus with two alleles at frequencies $p$ and $q$ ($p+q=1$), the
genotype frequencies in the next generation are $p^2$ (homozygote A), $2pq$
(heterozygote) and $q^2$ (homozygote a) — provided five conditions hold: no
mutation, no migration, no selection, random mating, and infinite population
size (no drift).

```mermaid
flowchart LR
  P["Allele freqs p, q"] --> SQ["p^2 + 2pq + q^2 = 1"]
  SQ --> EQ{Match observed?}
  EQ -->|yes| NULL["No evolution at this locus"]
  EQ -->|no| EVO["Some force acting"]
```

HW is powerful precisely because it is the **no-evolution baseline**: deviations
flag a force at work. With observed genotype counts you compute expected counts
under HW and test with a chi-square statistic, $\chi^2 = \sum (O-E)^2/E$. The
heterozygote frequency $2pq$ is maximised at $p=q=0.5$, reaching 0.5, and
vanishes as either allele becomes rare — a curve worth knowing by heart.

```plot
{"title": "Heterozygote frequency 2pq versus allele frequency", "xLabel": "allele frequency p", "yLabel": "2pq (heterozygotes)", "xRange": [0, 1], "yRange": [0, 0.6], "grid": true, "functions": [{"expr": "2*x*(1-x)", "label": "2pq", "color": "#2563eb"}]}
```

**Next:** reconstructing the tree of life from data.
