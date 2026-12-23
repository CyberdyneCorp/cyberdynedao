
# Substitution matrices and gap penalties

Alignment quality depends on the **scoring scheme**. For proteins, a
**substitution matrix** gives a log-odds score for each amino-acid pair:

$$s(a,b) = \frac{1}{\lambda} \log \frac{p_{ab}}{q_a q_b}$$

where $p_{ab}$ is the observed substitution frequency in related sequences and
$q_a q_b$ the chance expectation. **PAM** matrices are derived from closely
related sequences and extrapolated; **BLOSUM** matrices (e.g. BLOSUM62) are
derived directly from conserved blocks at a given identity threshold.

```mermaid
flowchart LR
  ALN["Trusted alignments"] --> FREQ["Substitution frequencies p_ab"]
  FREQ --> LOGODDS["Log-odds scores"]
  LOGODDS --> MAT["BLOSUM / PAM matrix"]
```

**Gap penalties** model insertions/deletions. An **affine** model charges a
large gap-opening cost plus a small per-residue extension cost:
$\gamma(g) = -(o + e \cdot g)$. This favours a few long gaps over many short
ones, matching how indels actually occur.

```plot
{"title": "Affine gap penalty vs gap length", "xLabel": "gap length g", "yLabel": "penalty magnitude", "xRange": [0, 20], "yRange": [0, 30], "grid": true, "functions": [{"expr": "10 + 1*x", "label": "open + extend*g", "color": "#dc2626"}]}
```

Choosing a matrix matched to expected divergence (e.g. BLOSUM45 for distant,
BLOSUM80 for close) materially changes which alignments are found.

**Next:** searching huge databases quickly with BLAST.
