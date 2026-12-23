
# What is bioinformatics and why it exists

**Bioinformatics** is the science of storing, searching and analysing
biological data with computers. It arose because biology became a data science:
DNA sequencing, mass spectrometry and high-throughput assays now produce
information faster than humans can read it, so algorithms and statistics are
required to extract biological meaning.

The discipline sits at the intersection of biology, computer science and
statistics. Typical questions include: *which gene does this sequence come
from?*, *how are two species related?*, *which mutation causes this disease?*
and *what does this protein do?*

```mermaid
flowchart LR
  BIO["Biology: cells, genomes, proteins"] --> DATA["Raw data: reads, spectra, images"]
  CS["Computer science: algorithms, data structures"] --> TOOLS["Tools & pipelines"]
  STAT["Statistics: inference, models"] --> TOOLS
  DATA --> TOOLS --> KNOW["Biological knowledge"]
```

A key driver is scale. Sequencing cost has fallen far faster than Moore's law:
the cost per genome dropped from roughly $100 million in 2001 to under $1000 by
the late 2010s. Falling cost means exponentially more data, which makes
computation the bottleneck rather than the lab bench.

```plot
{"title": "Sequencing data accumulation over time", "xLabel": "years since 2005", "yLabel": "relative data volume", "xRange": [0, 12], "yRange": [0, 30], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "data volume", "color": "#2563eb"}]}
```

**Next:** the molecules behind the data — DNA, RNA and protein.
