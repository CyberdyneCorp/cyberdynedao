
# Genes, non-coding DNA and repeats

A **gene** is a stretch of DNA transcribed into a functional product. In
eukaryotes a protein-coding gene has a **promoter**, **exons** (retained in
mature mRNA) and **introns** (spliced out), plus **untranslated regions** (UTRs)
that regulate translation and stability. **Alternative splicing** lets one gene
encode several proteins.

Most of the human genome is **non-coding**. Major classes include regulatory
elements (**enhancers, silencers, insulators**), genes for **non-coding RNAs**
(rRNA, tRNA, miRNA, lncRNA), and vast amounts of **repetitive DNA** — tandem
repeats (microsatellites) and interspersed **transposable elements** such as
**LINEs, SINEs (e.g. Alu)** and LTR retrotransposons. Repeats make assembly and
alignment hard because identical copies are ambiguous to place.

```mermaid
flowchart LR
  GENE["Protein-coding gene"] --> PROM["Promoter"]
  GENE --> UTR5["5' UTR"]
  GENE --> EXON["Exons"]
  GENE --> INTRON["Introns"]
  GENE --> UTR3["3' UTR"]
```

Repeat families differ in copy number; abundance falls off steeply from the
most common families, a roughly exponential decay:

```plot
{"title": "Repeat family abundance falls off (schematic)", "xLabel": "repeat family rank", "yLabel": "relative copy number", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "copy number", "color": "#dc2626"}]}
```

**Next:** the original way we read DNA — Sanger sequencing.
