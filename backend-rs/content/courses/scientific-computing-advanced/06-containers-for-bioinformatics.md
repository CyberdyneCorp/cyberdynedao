# Containers for bioinformatics

Conda pins packages, but the OS underneath can still differ. **Containers** go
further: they bundle the application *plus* its entire userspace — libraries,
tools, config — into one image that runs identically anywhere. Unlike a virtual
machine, a container shares the host kernel, so it is lightweight and starts in
seconds.

**Docker** is the standard for building images from a `Dockerfile`:

```dockerfile
FROM mambaorg/micromamba:1.5
RUN micromamba install -y -n base -c bioconda -c conda-forge \
    bwa=0.7.18 samtools=1.20
COPY pipeline.smk /work/
```

On HPC, plain Docker is usually forbidden (it needs root), so clusters use
**Singularity/Apptainer**, which runs as an unprivileged user and reads Docker
images directly:

```bash
apptainer pull docker://quay.io/biocontainers/samtools:1.20
apptainer exec samtools_1.20.sif samtools --version
```

Combine containers with Snakemake/Nextflow and you get the gold standard: each
rule runs in a pinned container, so the pipeline is byte-for-byte reproducible
years later. **BioContainers** publishes a ready image for nearly every
bioinformatics tool.

```mermaid
flowchart LR
    DF[Dockerfile] --> IMG[image: app + libs + OS userspace]
    IMG --> R1[run on laptop]
    IMG --> R2[run on HPC via Apptainer]
    IMG --> R3[run on cloud]
```

**Next:** AI- and GPU-accelerated scientific computing.
