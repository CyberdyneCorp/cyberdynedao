
# Scaling pipelines & performance

Genomics-scale data outgrows a laptop's interactive loop. Several strategies keep
Python fast and organised.

**Profile first.** Use `%timeit` or `cProfile` to find the real bottleneck
before optimising — intuition is usually wrong.

**Vectorise and chunk.** Replace loops with NumPy/pandas operations; for files
bigger than RAM, stream in chunks (`pd.read_csv(..., chunksize=10_000)`) or use
**Dask** / **Polars** for out-of-core, parallel dataframes.

**Workflow managers** (Snakemake, Nextflow) declare each step's inputs and
outputs so only stale steps rerun and independent steps run in parallel:

```python
rule align:
    input: "reads/{sample}.fastq"
    output: "bam/{sample}.bam"
    shell: "bwa mem ref.fa {input} | samtools sort -o {output}"
```

```mermaid
flowchart LR
  A[FASTQ] --> B[QC trim]
  B --> C[align]
  C --> D[quantify]
  D --> E[differential expression]
  E --> F[report]
```

**Parallelism** via `multiprocessing`, `joblib` or a cluster turns embarrassingly
parallel work (per-sample alignment) into near-linear speed-ups. With $p$
workers, runtime falls but Amdahl's law caps the gain at the serial fraction:

```plot
{"title": "Speed-up vs number of workers (Amdahl)", "xLabel": "workers", "yLabel": "speed-up", "xRange": [1, 10], "yRange": [1, 6], "grid": true, "functions": [{"expr": "1/(0.1 + 0.9/x)", "label": "10% serial", "color": "#16a34a"}]}
```

A declarative, parallel pipeline is both faster and more reproducible than a
monolithic script — each step is cached, logged and rerunnable.

**Next:** machine learning for biological prediction.
