
# Coverage and sequencing depth

**Coverage** (or **depth**) at a position is the number of reads overlapping
it. The expected genome-wide depth follows **Lander–Waterman**:

$$C = \frac{N \cdot L}{G}$$

where $N$ is the number of reads, $L$ the read length, and $G$ the genome size.
For human WGS, $30\times$ is a common target; clinical WES often aims for
$100\times$ over the exome because capture is uneven. Higher depth lets random
errors be **outvoted** by consensus, raising variant-calling sensitivity —
especially for heterozygous and low-frequency variants.

Reads land roughly at random, so per-base depth is approximately **Poisson**
with mean $C$. The probability a base is **missed entirely** (zero reads) is
$e^{-C}$, which shrinks fast with depth — the basis for choosing a target.

```mermaid
flowchart LR
  READS["N reads of length L"] --> MAP["Map to genome (size G)"]
  MAP --> DEPTH["Per-base depth ~ Poisson(C)"]
  DEPTH --> CALL["Confidence in calls grows with C"]
```

The chance of leaving a base uncovered falls exponentially with mean depth:

```plot
{"title": "Probability a base is uncovered vs mean depth", "xLabel": "mean coverage C", "yLabel": "P(zero reads) = exp(-C)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-x)", "label": "P(uncovered)", "color": "#dc2626"}]}
```

**Next:** what short vs long reads are good for.
