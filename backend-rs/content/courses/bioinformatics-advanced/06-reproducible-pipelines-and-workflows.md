
# Reproducible pipelines and workflows

A real analysis chains many tools; reproducing it months later, or on another
machine, is hard unless the pipeline is explicit and versioned.
**Reproducibility** rests on three pillars: a **workflow manager**, pinned
**environments**, and tracked **provenance**.

**Workflow managers** like **Nextflow** and **Snakemake** describe steps as a
**directed acyclic graph (DAG)** of tasks with declared inputs/outputs, enabling
automatic parallelism, resume-on-failure, and portability across HPC and cloud.
**Containers** (Docker, Singularity) and environment files (Conda) pin exact tool
versions so results do not drift.

```mermaid
flowchart LR
  RAW["Raw data"] --> QC["QC (FastQC)"]
  QC --> MAP["Mapping"]
  MAP --> CALL["Calling / quantify"]
  CALL --> REPORT["Report (MultiQC)"]
  ENV["Containers + pinned versions"] -.-> MAP
  ENV -.-> CALL
```

Workflow managers also cache completed steps, so re-running after a change only
recomputes affected tasks — runtime grows with the *changed* fraction, not the
whole pipeline, saving large amounts of compute on iterative work.

```plot
{"title": "Re-run cost vs fraction of pipeline changed", "xLabel": "fraction of steps changed (%)", "yLabel": "recompute cost (%)", "xRange": [0, 100], "yRange": [0, 100], "grid": true, "functions": [{"expr": "x", "label": "only changed steps rerun", "color": "#16a34a"}]}
```

Standards like **FAIR** (Findable, Accessible, Interoperable, Reusable) and
recorded random seeds complete reproducible practice.

**Next:** integrating many data types into one picture.
