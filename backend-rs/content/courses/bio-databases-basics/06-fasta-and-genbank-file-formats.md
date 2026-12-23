
# FASTA and GenBank file formats

The **FASTA** format is the lingua franca of sequence data: a single header line
beginning with `>` (the identifier and free-text description) followed by the
sequence on subsequent lines, in one-letter IUPAC codes (`ACGT`/`U` for nucleic
acids, 20 letters for amino acids, plus ambiguity codes like `N`). It is plain
text, trivially parsable, and carries no annotation — just the residues.

```
>sp|P68871|HBB_HUMAN Hemoglobin subunit beta
MVHLTPEEKSAVTALWGKVNVDEVGGEALGRLLVVYPWTQRFFESFGDLSTPDAVMGNPKV
```

The **GenBank flat file** is far richer: a structured record with a `LOCUS`
line (length, molecule type, date), `DEFINITION`, `ACCESSION`, `VERSION`, the
`SOURCE`/organism, a **FEATURES** table annotating genes, CDS, exons and their
coordinates, and the `ORIGIN` sequence block. Coordinates and qualifiers in the
features table are what let a browser draw a gene model.

```mermaid
flowchart TB
  GB["GenBank flat file"] --> H["LOCUS / DEFINITION / VERSION"]
  GB --> F["FEATURES: gene, CDS, exon coords"]
  GB --> O["ORIGIN: the sequence"]
  GB -->|strip annotation| FASTA["FASTA: header + residues"]
```

Other formats specialise: **FASTQ** adds per-base Phred quality scores for raw
reads, **GFF/GTF** describe genome annotation as tab-delimited features, and
**PDB/mmCIF** hold atomic coordinates. Choosing the right format — and parsing
it robustly — is a daily bioinformatics skill.

**Next:** searching and retrieving records from the web.
