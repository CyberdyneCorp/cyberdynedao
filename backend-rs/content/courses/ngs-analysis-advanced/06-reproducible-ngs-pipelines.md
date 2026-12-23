
# Reproducible NGS pipelines

Real analyses chain dozens of steps over many samples; doing this by hand is
unreproducible. **Workflow managers** — **Nextflow** and **Snakemake** — express
the pipeline as a **directed acyclic graph (DAG)** of tasks with declared
inputs/outputs, so the engine resolves dependencies, runs independent steps in
**parallel**, resumes from cached results after failure, and scales the same
code from a laptop to HPC/SLURM and cloud.

**Reproducibility** rests on three pillars: **containers** (Docker/Singularity)
or **conda** to pin every tool version; **version control** of the workflow code;
and **parameter/config** capture so a run is fully described. The
**nf-core** project provides community-curated, peer-reviewed Nextflow pipelines
(`nf-core/sarek` for germline+somatic, `nf-core/rnaseq`) that bake in best
practices and testing. The payoff is determinism: the same inputs and container
hashes yield the same VCF.

```mermaid
flowchart LR
  CFG["Pinned config + containers"] --> WF["Nextflow / Snakemake DAG"]
  WF --> QC["QC + trim"]
  QC --> ALN["Align"]
  ALN --> CALL["Call + filter"]
  CALL --> OUT["Versioned outputs + reports"]
```

Wall-clock time falls with parallel workers but plateaus (Amdahl's law) once the
serial fraction dominates:

```plot
{"title": "Pipeline runtime vs parallel workers (Amdahl)", "xLabel": "workers", "yLabel": "relative runtime", "xRange": [1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.2+0.8/x", "label": "runtime", "color": "#dc2626"}]}
```

**Next:** benchmarking against truth sets.
