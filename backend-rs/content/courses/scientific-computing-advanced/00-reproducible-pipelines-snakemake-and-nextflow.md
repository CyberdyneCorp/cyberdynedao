# Reproducible pipelines: Snakemake and Nextflow

A real analysis is a chain of steps — QC, trim, align, call variants, annotate.
Wiring them with a hand-written Bash script breaks the moment one step fails
halfway. **Workflow managers** model the analysis as a **directed acyclic graph
(DAG)** of rules: each rule declares its inputs, outputs and command, and the
engine computes the order, runs independent steps in parallel, resumes after
failure, and re-runs only what is out of date.

**Snakemake** is Python-flavoured and rule-based:

```python
rule align:
    input:  reads="reads/{sample}.fq", ref="ref.fa"
    output: "aln/{sample}.bam"
    threads: 8
    shell:  "bwa mem -t {threads} {input.ref} {input.reads} | samtools sort -o {output}"
```

The `{sample}` **wildcard** lets one rule fan out over every sample. **Nextflow**
takes a dataflow approach with *channels* and *processes* and excels at running
the same pipeline across laptops, clusters and clouds; **nf-core** curates
community-vetted pipelines.

```mermaid
flowchart LR
    QC[fastqc] --> TRIM[trim]
    TRIM --> ALIGN[bwa mem]
    ALIGN --> SORT[samtools sort]
    SORT --> CALL[variant calling]
    CALL --> ANN[annotate]
```

Because the DAG plus pinned environments fully specify the computation, anyone
can reproduce your results from raw data with one command.

**Next:** submitting work to an HPC scheduler.
