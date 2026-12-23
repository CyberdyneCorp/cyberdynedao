
# Quantification: label-free, SILAC & TMT

Identifying peptides is only half the job; biology needs **how much**. Three
quantification families dominate, differing in where samples are combined.

```mermaid
flowchart LR
  A["Samples"] --> B{"Quant strategy"}
  B --> C["Label-free (LFQ): separate runs"]
  B --> D["SILAC: metabolic heavy labels"]
  B --> E["TMT/iTRAQ: isobaric tags"]
```

**Label-free quantification (LFQ)** runs each sample separately and compares
either the integrated MS1 peak area (intensity) or spectral counts. It is cheap
and unlimited in sample number but sensitive to run-to-run variation and missing
values.

**SILAC** feeds cells media with heavy isotopes (e.g. $^{13}\text{C}_6$-lysine);
light and heavy samples are mixed early, so the same peptide appears as a doublet
in MS1 and the area ratio gives relative abundance with minimal technical error.

**TMT/iTRAQ** uses **isobaric tags**: chemically identical mass at MS1, so labeled
peptides co-elute and co-isolate, but on fragmentation each tag releases a
distinct low-mass **reporter ion** whose intensity quantifies that channel. TMT
multiplexes up to 18 samples in one run, boosting throughput — though
co-isolation of interfering ions causes **ratio compression**. Measured ratios
trend toward the true ratio but are dampened:

```plot
{"title": "TMT ratio compression", "xLabel": "true fold-change", "yLabel": "measured fold-change", "xRange": [0,10], "yRange": [0,10], "grid": true, "functions": [{"expr": "x", "label": "ideal (no compression)", "color": "#16a34a"}, {"expr": "8*x/(3+x)", "label": "compressed", "color": "#dc2626"}]}
```

**Next:** check your understanding of the methods.
