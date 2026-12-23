
# The four forces of evolution

Evolution is, mechanically, **change in allele frequencies** across generations.
Four processes drive it. Selection is only one of them.

- **Mutation** introduces new alleles, but is too slow alone to shift frequencies
  much per generation (rates ~$10^{-8}$ per site).
- **Natural selection** systematically favours alleles by their fitness effects.
- **Genetic drift** is random change from finite sampling of gametes; it is
  strong in **small populations** and can fix or lose alleles by chance.
- **Gene flow** (migration) mixes populations, homogenising their gene pools and
  opposing divergence.

```mermaid
flowchart TB
  GP["Gene pool"] --> MUT["Mutation: + new alleles"]
  GP --> SEL["Selection: directional, non-random"]
  GP --> DRIFT["Drift: random, ~1/N strength"]
  GP --> FLOW["Gene flow: homogenising"]
```

Drift matters because its strength scales with **1/N** (N = population size).
In a small population, allele frequencies wander widely each generation; in a
large one they are stable. This is why bottlenecks and founder events erode
diversity. The expected loss of heterozygosity per generation is $1/(2N)$, so
the heterozygosity remaining falls geometrically with population size.

```plot
{"title": "Strength of genetic drift versus population size", "xLabel": "population size N", "yLabel": "drift variance ~ 1/(2N)", "xRange": [1, 20], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "1/(2*x)", "label": "drift per generation", "color": "#dc2626"}]}
```

**Next:** the lines of evidence that evolution has happened.
