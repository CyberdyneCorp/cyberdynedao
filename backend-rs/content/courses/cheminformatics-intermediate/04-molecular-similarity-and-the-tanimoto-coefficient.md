
# Molecular similarity and the Tanimoto coefficient

Once molecules are fingerprints, similarity is a set-overlap calculation. The
standard metric is the **Tanimoto (Jaccard) coefficient**. For two bit-vectors
with $a$ bits set in the first, $b$ in the second and $c$ in common:

$$T = \frac{c}{a + b - c}$$

$T$ ranges from $0$ (no shared features) to $1$ (identical fingerprints). The
**Dice coefficient** $D = \frac{2c}{a+b}$ weights the intersection more
heavily. The empirical **similarity principle** holds that structurally similar
molecules *tend* to have similar bioactivity — the basis for screening by
similarity to a known active.

```mermaid
flowchart LR
  A[Query fingerprint] --> C[Compare]
  B[Database fingerprints] --> C
  C --> D[Tanimoto score]
  D --> E["Rank; threshold ~0.7 ECFP4"]
```

A common rule of thumb is that an ECFP4 Tanimoto above ~0.7 suggests likely
shared activity, though this is descriptor-dependent and not a guarantee
(*activity cliffs* break it). As the count of shared bits $c$ grows for fixed
$a+b$, Tanimoto rises toward 1.

```plot
{"title": "Tanimoto vs shared bits (a+b fixed at 20)", "xLabel": "shared bits c", "yLabel": "Tanimoto", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(20-x)", "label": "T = c/(a+b-c)", "color": "#16a34a"}]}
```

**Next:** searching by substructure with SMARTS.
