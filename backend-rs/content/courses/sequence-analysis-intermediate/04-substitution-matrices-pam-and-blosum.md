
# Substitution matrices: PAM and BLOSUM

For proteins, a **substitution matrix** gives a log-odds score for every
amino-acid pair, derived from how often each substitution is observed in related
sequences versus chance:

$$s(a,b) = \frac{1}{\lambda} \log \frac{p_{ab}}{q_a q_b}$$

where $p_{ab}$ is the observed joint frequency and $q_a q_b$ the expected one.

**PAM** matrices (Dayhoff) are built from closely related sequences and a model
of **accepted point mutations**, then extrapolated to longer distances by matrix
multiplication — so PAM250 represents distant relatives. **BLOSUM** matrices are
built directly from conserved **blocks** clustered at an identity threshold:
BLOSUM62 (the BLAST default) uses blocks at 62% identity.

```mermaid
flowchart LR
  ALN["Trusted alignments / blocks"] --> FREQ["Observed frequencies p_ab"]
  FREQ --> LO["Log-odds scores"]
  LO --> MAT["PAM / BLOSUM matrix"]
  MAT --> SCORE["Used in alignment & BLAST"]
```

The two families run in **opposite directions**: a *higher* PAM number means
*more* divergence, whereas a *higher* BLOSUM number means *less*. So BLOSUM45 (or
PAM250) suits distant homologs while BLOSUM80 (or PAM30) suits close ones. The
right matrix for the expected divergence maximises sensitivity.

```plot
{"title": "Match score declines with evolutionary distance", "xLabel": "PAM distance (more divergence)", "yLabel": "average identity score", "xRange": [0, 250], "yRange": [0, 5], "grid": true, "functions": [{"expr": "5*exp(-0.01*x)", "label": "score shrinks as PAM rises", "color": "#dc2626"}]}
```

**Next:** affine gaps and tuning the gap model.
