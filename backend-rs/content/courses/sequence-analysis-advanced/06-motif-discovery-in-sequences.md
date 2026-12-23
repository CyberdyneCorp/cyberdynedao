
# Motif discovery in sequences

A **motif** is a short, recurring pattern with biological meaning — a
transcription-factor binding site, a splice signal, a kinase target. **Motif
discovery** finds such patterns *de novo* in a set of sequences thought to share
one, without a prior alignment.

Two model families dominate. **Enumerative** methods scan candidate words and
test for over-representation. **Probabilistic** methods fit a position-weight
matrix: **MEME** uses expectation-maximisation, and **Gibbs sampling** uses
stochastic search, both refining a motif model against a background.

```mermaid
flowchart TB
  SEQ["Co-regulated sequences"] --> INIT["Initial motif guess"]
  INIT --> SCAN["Score occurrences (EM / Gibbs)"]
  SCAN --> UPDATE["Update position-weight matrix"]
  UPDATE --> SCAN
  UPDATE --> PWM["Converged motif + logo"]
```

The hard part is the signal-to-noise problem: a real motif is a faint pattern
buried in random background, and the chance of a spurious match rises as the
search space (sequence set size times length) grows.

```plot
{"title": "Expected random motif hits vs background size", "xLabel": "total background length (kb)", "yLabel": "expected chance hits", "xRange": [0, 20], "yRange": [0, 20], "grid": true, "functions": [{"expr": "1*x", "label": "hits scale with background", "color": "#dc2626"}]}
```

Discovered motifs are validated by statistical significance (E-value) and by
matching curated databases such as JASPAR for transcription-factor sites.

**Next:** protein domains, families and structure-aware alignment.
