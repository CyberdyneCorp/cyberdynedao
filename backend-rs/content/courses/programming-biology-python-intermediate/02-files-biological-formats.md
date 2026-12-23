
# Files & biological formats

Biology lives in text files. Open them with a **context manager** so they close
automatically even on error:

```python
with open("reads.fastq") as fh:
    for line in fh:
        process(line.rstrip())
```

Key formats you will meet:

- **FASTA** — `>header` line then sequence lines. Genomes, proteins.
- **FASTQ** — four lines per read: id, sequence, `+`, Phred quality string.
- **CSV/TSV** — sample sheets, count matrices, metadata.
- **GFF/BED** — genomic feature coordinates.

A minimal FASTA parser, yielding `(header, sequence)` pairs:

```python
def read_fasta(path):
    header, seq = None, []
    with open(path) as fh:
        for line in fh:
            line = line.rstrip()
            if line.startswith(">"):
                if header:
                    yield header, "".join(seq)
                header, seq = line[1:], []
            else:
                seq.append(line)
    if header:
        yield header, "".join(seq)
```

```mermaid
flowchart LR
  A[FASTA/FASTQ file] --> B[open + iterate lines]
  B --> C[parse records]
  C --> D[dict / list of seqs]
  D --> E[downstream analysis]
```

FASTQ Phred quality $Q$ encodes error probability as $Q = -10 \log_{10} P$, so
the chance a base is wrong falls steeply as $Q$ rises:

```plot
{"title": "Phred quality vs error probability", "xLabel": "Phred Q", "yLabel": "error probability", "xRange": [0, 40], "yRange": [0, 1], "grid": true, "functions": [{"expr": "10^(-x/10)", "label": "P(error)", "color": "#dc2626"}]}
```

**Next:** fast numerical arrays with NumPy.
