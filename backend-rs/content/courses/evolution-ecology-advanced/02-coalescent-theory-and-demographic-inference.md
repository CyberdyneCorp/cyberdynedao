
# Coalescent theory and demographic inference

The **coalescent** runs evolution backward: trace sampled lineages until they
merge (coalesce) into common ancestors. For a sample of $k$ lineages in a
Wright-Fisher population of effective size $N_e$, the expected time to the next
coalescence is $\frac{2N_e}{\binom{k}{2}}$ — fast when many lineages remain,
slow as few are left. This gives a powerful, computationally cheap framework for
simulation (msprime) and inference.

```mermaid
flowchart TB
  SAMP["k sampled lineages today"] --> C1["Pairs coalesce (rate ~ k^2)"]
  C1 --> C2["Fewer lineages, slower coalescence"]
  C2 --> MRCA["Most recent common ancestor"]
  MRCA --> INFER["Infer Ne, growth, migration, selection"]
```

Because coalescence rate scales with **1/N_e**, the genealogy encodes
demographic history: bottlenecks compress coalescences, expansions stretch them.
Methods such as **PSMC/MSMC**, **dadi** and **SMC++** read the site-frequency
spectrum or pairwise heterozygosity to reconstruct ancestral population sizes
through time. The expected pairwise coalescence time scales directly with $N_e$,
so estimated diversity rises with the effective population size you infer.

```plot
{"title": "Expected pairwise coalescence time versus effective size", "xLabel": "effective population size Ne (relative)", "yLabel": "expected coalescence time", "xRange": [0, 10], "yRange": [0, 20], "grid": true, "functions": [{"expr": "2*x", "label": "E[T2] = 2 Ne", "color": "#16a34a"}]}
```

**Next:** the evolutionary arms races between species.
