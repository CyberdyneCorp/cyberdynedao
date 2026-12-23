
# Beyond small molecules: peptides, oligonucleotides and conjugates

When a target is "undruggable" by small molecules — a flat protein–protein
interface, an RNA, or a gene — larger modalities take over.

- **Therapeutic peptides** access PPIs and receptors with high specificity but
  suffer protease degradation and poor oral uptake; chemists fight back with
  D-amino acids, N-methylation, **stapled** (cross-linked α-helix) and cyclic
  peptides, and lipidation (semaglutide).
- **Oligonucleotides** act on the genetic message: **antisense (ASO)** and
  **siRNA** silence target mRNAs; the chemistry (phosphorothioate backbone,
  2′-MOE/LNA sugars, **GalNAc** conjugation for liver delivery) is the whole
  battle for stability and uptake.
- **Antibody–drug conjugates (ADCs)** marry an antibody's targeting to a potent
  cytotoxic **payload** via a cleavable or non-cleavable **linker**, widening the
  therapeutic window for oncology.
- **mRNA and gene therapies** deliver instructions rather than drugs.

These modalities trade developability for reach: as **molecular size grows**,
accessible target space *expands* but oral bioavailability *collapses*, a defining
tension of modern pharma. Oral bioavailability falls sharply with molecular
weight beyond the small-molecule regime:

```plot
{"title": "Oral bioavailability declines with molecular size", "xLabel": "molecular weight (relative)", "yLabel": "oral bioavailability (relative)", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "oral F", "color": "#dc2626"}]}
```

```mermaid
flowchart TB
  TARG["Undruggable target"] --> PEP["Peptides (stapled/cyclic)"]
  TARG --> OLI["Oligonucleotides (ASO/siRNA, GalNAc)"]
  TARG --> ADC["Antibody-drug conjugates"]
  TARG --> GEN["mRNA / gene therapy"]
```

**Next:** computation and AI that now drive design.
