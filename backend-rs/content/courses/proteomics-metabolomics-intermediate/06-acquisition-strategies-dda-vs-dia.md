
# Acquisition strategies: DDA vs DIA

The instrument cannot fragment everything at once, so the **acquisition method**
decides which precursors get an MS2 scan. The two paradigms are
**data-dependent acquisition (DDA)** and **data-independent acquisition (DIA)**.

```mermaid
flowchart TB
  subgraph DDA
    A["MS1 survey"] --> B["Pick top-N most intense"]
    B --> C["Fragment each in turn"]
  end
  subgraph DIA
    D["MS1 survey"] --> E["Fragment fixed m/z windows"]
    E --> F["All precursors in window co-fragment"]
  end
```

In **DDA**, the software picks the **top-N** most intense precursors per cycle for
MS2. It is simple and gives clean, interpretable spectra, but it is stochastic:
low-abundance peptides are often missed, causing **missing values** across runs.

In **DIA** (e.g. SWATH), the analyzer steps through fixed isolation windows and
fragments **all** precursors in each window, producing complex multiplexed MS2
spectra. DIA samples the sample comprehensively and reproducibly, eliminating the
top-N bottleneck — at the cost of harder deconvolution, handled by spectral
libraries or library-free tools (DIA-NN, Spectronaut) often using deep learning
to predict spectra. The number of peptides identified rises with gradient length
but saturates as the most ionizable species are exhausted:

```plot
{"title": "IDs vs gradient length (saturating)", "xLabel": "gradient length (relative)", "yLabel": "peptides identified", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "8*x/(2+x)/8.5", "label": "depth of coverage", "color": "#16a34a"}]}
```

**Next:** turning spectra into numbers — quantification.
