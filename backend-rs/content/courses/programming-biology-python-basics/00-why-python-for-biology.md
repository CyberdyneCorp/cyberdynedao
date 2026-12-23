
# Why Python for biology

Modern biology is a data science. A single Illumina run yields hundreds of
gigabytes of reads; a flow-cytometry experiment, millions of cells; a screen,
thousands of dose-response curves. **Python** has become the lingua franca for
turning that data into knowledge because it is readable, free, and backed by a
mature scientific stack: **NumPy** and **pandas** for arrays and tables,
**Matplotlib** for figures, **Biopython** for sequences, **scikit-learn** for
modelling, and **Jupyter** for narrative notebooks.

```mermaid
flowchart LR
  A[Raw data: FASTQ, CSV, FASTA] --> B[Python script / notebook]
  B --> C[NumPy / pandas]
  C --> D[Statistics & models]
  D --> E[Matplotlib figures]
  E --> F[Reproducible report]
```

You write Python in two modes: an **interactive interpreter** (or Jupyter cell)
for exploration, and **scripts** (`.py` files) for pipelines you rerun. A first
program is one line:

```python
print("Hello, genome")
```

Python is **interpreted** and **dynamically typed**: you never declare types,
and indentation — not braces — defines blocks. That forces clean, uniform
layout, which matters when a wet-lab colleague has to read your analysis.

**Next:** the numeric and text types you will use every day.
