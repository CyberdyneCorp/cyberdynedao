
# Workflow management with Snakemake

Make struggles with many similar files and clusters. **Snakemake** (Python-
based, *Köster & Rahmann, 2012*) generalises it: rules use **wildcards** to
process many samples and can run on a cluster or cloud.

```python
SAMPLES = ["s1", "s2", "s3"]

rule all:
    input: expand("results/{s}.txt", s=SAMPLES)

rule analyse:
    input:  "data/{s}.fastq"
    output: "results/{s}.txt"
    threads: 4
    shell:  "analyse --in {input} --out {output} -t {threads}"
```

Snakemake builds a **directed acyclic graph (DAG)** of jobs, runs independent
branches in parallel, and re-executes only what is out of date:

```mermaid
flowchart LR
  D1[data/s1.fastq] --> A1[analyse s1] --> R1[results/s1.txt]
  D2[data/s2.fastq] --> A2[analyse s2] --> R2[results/s2.txt]
  R1 --> Agg[rule all]
  R2 --> Agg
```

```bash
snakemake -n              # dry run: show the plan
snakemake --cores 8       # execute, 8 cores
```

Each rule can declare its own **conda environment** or **container**, so the
whole multi-step analysis is portable and reproducible. **Nextflow** offers a
similar dataflow model favoured in genomics (nf-core).

**Next:** continuous integration.
