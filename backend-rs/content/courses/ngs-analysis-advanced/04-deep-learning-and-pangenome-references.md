
# Deep learning and pangenome references

Two advances reshaped accuracy. **DeepVariant** (Google) reframes variant
calling as **image classification**: it renders the read pileup at each
candidate site as a multi-channel tensor (base, base quality, mapping quality,
strand, support) and a **convolutional neural network** classifies the genotype
(`0/0`, `0/1`, `1/1`). Trained on truth sets, it learns platform error patterns
implicitly and tops short- and long-read benchmarks; **PEPPER-Margin-DeepVariant**
extends this to Nanopore.

The second is the **pangenome graph reference**. A single linear reference
(GRCh38) carries **reference bias**: reads bearing non-reference alleles map
worse, hurting calls in diverse or highly variable regions. A **graph genome**
(the **Human Pangenome Reference Consortium**'s draft, tools **vg giraffe**,
**minigraph-cactus**) encodes many haplotypes as nodes and edges, so reads align
to the closest path. This reduces reference bias and improves variant recall,
especially for indels and the MHC.

```mermaid
flowchart LR
  PILE["Pileup at site"] --> IMG["Render to tensor"]
  IMG --> CNN["CNN genotype classifier"]
  CNN --> GT["0/0 | 0/1 | 1/1"]
  REFG["Pangenome graph"] --> GIR["vg giraffe align"]
  GIR --> CALL["Reduced reference bias"]
```

Adding haplotypes to the graph reference cuts reference bias, with diminishing
returns as the panel saturates the common variation:

```plot
{"title": "Reference-bias reduction vs haplotypes in graph", "xLabel": "haplotypes added", "yLabel": "fraction of bias removed", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "bias removed", "color": "#16a34a"}]}
```

**Next:** building reproducible pipelines.
