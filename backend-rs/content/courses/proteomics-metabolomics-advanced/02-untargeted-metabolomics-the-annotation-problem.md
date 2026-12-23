
# Untargeted metabolomics & the annotation problem

Metabolomics measures small molecules ($<1500\,\text{Da}$). **Targeted** assays
quantify a known panel with standards; **untargeted** profiling tries to capture
everything and discover the unexpected. The catch: identifying an unknown small
molecule from its mass alone is far harder than identifying a peptide, because
metabolites have no simple polymer alphabet.

```mermaid
flowchart LR
  A["LC-MS raw data"] --> B["Peak detection (XCMS)"]
  B --> C["Alignment + grouping -> features"]
  C --> D["Accurate mass + isotopes -> formula"]
  D --> E["MS/MS spectral matching"]
  E --> F["Annotation (confidence level)"]
```

A high-resolution mass and isotope pattern constrain the **molecular formula**,
but many isomers share a formula. MS/MS fragmentation and matching to libraries
(METLIN, MassBank, GNPS) narrow it further. The field reports a **confidence
level** (Schymanski 1–5): level 1 = confirmed with a reference standard, down to
level 5 = exact mass only.

The bottleneck is coverage: a typical study detects thousands of **features**
(unique $m/z$–retention-time pairs) yet annotates only a minority — the **dark
metabolome**. Annotated fraction grows slowly as more orthogonal evidence is
added:

```plot
{"title": "Annotated fraction vs evidence layers", "xLabel": "evidence layers used", "yLabel": "fraction annotated", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "annotation coverage", "color": "#16a34a"}]}
```

**Next:** how deep learning is rewriting spectrum interpretation.
