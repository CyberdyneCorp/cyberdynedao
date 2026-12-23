
# The central dogma of molecular biology

The **central dogma**, stated by **Francis Crick** in 1958, describes the
directional flow of sequence information in the cell: DNA is **replicated** into
DNA, **transcribed** into RNA, and RNA is **translated** into protein. Crucially,
information does not flow from protein back into nucleic acid.

```mermaid
flowchart LR
  DNA["DNA"] -->|replication| DNA2["DNA"]
  DNA -->|transcription| RNA["RNA (mRNA)"]
  RNA -->|translation| PROT["Protein"]
  RNA -.->|reverse transcription| DNA
```

The dashed arrow marks **reverse transcription** (RNA -> DNA), discovered in
retroviruses such as HIV and used by the enzyme **reverse transcriptase**. It is
a real but special-case route, not the default direction.

The dogma is about **sequence information**, not a ban on feedback: proteins
heavily regulate when and how much DNA is transcribed. Each step amplifies — one
gene can yield many mRNA copies, and each mRNA can be translated many times, so
protein output can rise far above the gene-copy number with saturating gain:

```plot
{"title": "Amplification across the central dogma", "xLabel": "transcription/translation activity", "yLabel": "protein output (relative)", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturating output", "color": "#16a34a"}]}
```

**Next:** how DNA is copied before a cell divides.
