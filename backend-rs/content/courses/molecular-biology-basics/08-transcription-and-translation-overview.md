
# Transcription and translation overview

**Transcription** copies a gene into RNA. **RNA polymerase** binds a **promoter**,
unwinds the DNA, and synthesises an RNA strand complementary to the template,
reading 3'->5' and building RNA 5'->3'. In eukaryotes the **pre-mRNA** is then
**capped** (5' 7-methylguanosine), **spliced** (introns removed) and
**polyadenylated** (poly-A tail) before export.

**Translation** decodes the mRNA into protein at the **ribosome**. The mRNA is
read in three-base **codons**; **tRNAs** carrying amino acids match their
**anticodon** to each codon. Synthesis begins at the **start codon (AUG)** and
ends at a **stop codon**.

```mermaid
flowchart LR
  GENE["Gene (DNA)"] -->|RNA polymerase| PRE["pre-mRNA"]
  PRE -->|cap, splice, poly-A| MRNA["mature mRNA"]
  MRNA -->|export| RIB["Ribosome"]
  RIB -->|tRNA reads codons| PROT["Polypeptide"]
```

A ribosome elongates a chain at a roughly steady rate (a few to ~20 amino acids
per second), so protein length grows nearly linearly with elongation time until
the stop codon:

```plot
{"title": "Polypeptide elongation over time", "xLabel": "time (relative)", "yLabel": "amino acids added", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "steady elongation", "color": "#16a34a"}]}
```

**Next:** how codons map to amino acids.
