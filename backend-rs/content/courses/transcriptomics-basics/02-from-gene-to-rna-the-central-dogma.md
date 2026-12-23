
# From gene to RNA: the central dogma

RNA-seq measures the **product of transcription**. In eukaryotes, RNA
polymerase II transcribes a **pre-mRNA** that is processed: a **5' cap** is
added, **introns are spliced out**, and a **poly(A) tail** of ~100–250 adenines
is appended. The mature mRNA is exported and translated.

Two features matter for RNA-seq. First, the **poly(A) tail** lets us capture
mRNA with **oligo-dT** beads. Second, **alternative splicing** means one gene can
produce many **isoforms**; a read mapping to a shared exon cannot, by itself,
tell us which isoform it came from.

```mermaid
flowchart LR
  DNA["Gene (DNA)"] --> PRE["Pre-mRNA"]
  PRE --> CAP["5' cap + splicing + poly(A)"]
  CAP --> MRNA["Mature mRNA"]
  MRNA --> ISO["Isoforms (alternative splicing)"]
```

The **steady-state** level of an mRNA reflects a balance between its synthesis
rate and its degradation. With first-order decay, after transcription stops the
abundance falls exponentially with a transcript-specific half-life:

```plot
{"title": "mRNA decays exponentially after transcription stops", "xLabel": "time (half-lives)", "yLabel": "relative mRNA level", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "mRNA level", "color": "#dc2626"}]}
```

**Next:** how an RNA-seq library is built in the lab.
