
# False discovery rate & target-decoy

With millions of spectra searched, some high-scoring PSMs are wrong by chance.
Reporting them uncontrolled would corrupt the result. Proteomics controls the
**false discovery rate (FDR)** — the expected fraction of accepted
identifications that are incorrect — using the elegant **target-decoy** strategy.

```mermaid
flowchart LR
  A["Target proteins (real)"] --> C["Combined database"]
  B["Decoy proteins (reversed/shuffled)"] --> C
  C --> D["Search all spectra"]
  D --> E["Count target vs decoy hits above score t"]
  E --> F["Estimate FDR, set threshold"]
```

A **decoy** database of reversed or randomized sequences is searched alongside
the real (target) one. Decoy hits cannot be correct, so they estimate the rate of
false target hits at any score threshold $t$:

$$\text{FDR}(t) = \frac{N_{\text{decoy}}(t)}{N_{\text{target}}(t)}$$

The community standard is **1% FDR** at the PSM, peptide and protein levels. As
the score threshold is relaxed, identifications rise but so does the false
fraction — the trade-off curve every analyst tunes:

```plot
{"title": "FDR vs identifications as threshold relaxes", "xLabel": "identifications accepted (relative)", "yLabel": "FDR", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "x/(x+8)", "label": "estimated FDR", "color": "#dc2626"}]}
```

A related per-hit measure, the **posterior error probability (PEP)**, gives the
probability that one specific match is wrong, complementing the global FDR.

**Next:** how spectra are acquired — DDA vs DIA.
