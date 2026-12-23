
# Biopython for sequences

**Biopython** is the de facto toolkit for biological computation in Python. Its
`Seq` and `SeqRecord` objects, `SeqIO` parsers and Entrez clients save you from
hand-rolling parsers.

```python
from Bio.Seq import Seq
from Bio import SeqIO

dna = Seq("ATGGCCATTGTAATGGGCCGCTGAAAGGGTGCCCGATAG")
dna.complement()           # base-pairing
dna.reverse_complement()   # the antisense strand
mrna = dna.transcribe()    # T -> U
protein = dna.translate()  # to_stop also available
```

Parse a whole file lazily with `SeqIO`:

```python
for record in SeqIO.parse("genome.fasta", "fasta"):
    print(record.id, len(record.seq))
```

```mermaid
flowchart LR
  A[FASTA / GenBank] -->|SeqIO.parse| B[SeqRecord]
  B --> C[Seq object]
  C --> D[transcribe]
  C --> E[translate]
  C --> F[reverse_complement]
```

Biopython also wraps **BLAST**, **Entrez** (programmatic NCBI access) and
alignment I/O, so a single script can fetch sequences, search a database and
parse hits. Sequence alignment scores decay with evolutionary distance, the
intuition behind every homology search:

```plot
{"title": "Alignment identity decays with divergence", "xLabel": "evolutionary distance", "yLabel": "% identity", "xRange": [0, 10], "yRange": [0, 100], "grid": true, "functions": [{"expr": "100*exp(-0.3*x)", "label": "identity", "color": "#dc2626"}]}
```

**Next:** turning results into publication-quality figures.
