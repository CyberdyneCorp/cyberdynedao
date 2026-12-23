
# The human microbiome and metagenomics

The **microbiome** is the community of microbes (and their genes) living in and
on us — densest in the gut, where ~10^13-10^14 cells rival our own. It aids
digestion (short-chain fatty acids from fibre), trains immunity, excludes
pathogens (**colonisation resistance**) and synthesises vitamins.

Because most members are unculturable, we study them by **sequencing** DNA
directly:

```mermaid
flowchart LR
  SAMP["Stool / swab sample"] --> EXT["DNA extraction"]
  EXT --> AMP["16S rRNA amplicon  OR  shotgun metagenome"]
  AMP --> SEQ["High-throughput sequencing"]
  SEQ --> BIN["ASVs / MAGs, taxonomy"]
  BIN --> FUNC["Diversity + functional profiling"]
```

**16S rRNA amplicon** sequencing identifies *who is there*; **shotgun
metagenomics** sequences all DNA to recover *what they can do* (functional
genes) and assemble **metagenome-assembled genomes (MAGs)**. **Alpha diversity**
measures richness within a sample; **beta diversity** compares samples.

As sequencing depth grows, more species are detected, but the **rarefaction
curve** saturates as rare taxa are exhausted — a key check that a sample was
sampled deeply enough:

```plot
{"title": "Rarefaction: species detected vs sequencing depth", "xLabel": "reads sampled (relative)", "yLabel": "fraction of species detected", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1.5)", "label": "saturating richness", "color": "#16a34a"}]}
```

**Dysbiosis** is linked to IBD, obesity and infection; **faecal microbiota
transplant** treats recurrent *C. difficile*, and engineered consortia are an
active therapeutic frontier.

**Next:** how communities resist treatment.
