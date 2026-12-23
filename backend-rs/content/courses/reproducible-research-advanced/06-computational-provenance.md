
# Computational provenance

**Provenance** is the recorded lineage of a result: which inputs, which code
version, which parameters and environment produced *this* figure. Reproducibility
asks "can I get the same answer again?"; provenance answers "how exactly was this
answer made?".

```mermaid
flowchart LR
  In[Input data + hash] --> Run[Run: code SHA + params + env]
  Run --> Out[Output + metadata]
  Out --> Prov[Provenance record: who, what, when, how]
```

Levels of capture, from light to complete:

- **Manual** — log the Git commit, seed and parameters in the output's metadata
  or filename.
- **Workflow-native** — Snakemake/Nextflow write reports and a DAG; tools like
  **MLflow** or **Weights & Biases** log every run's params, metrics and
  artifacts automatically.
- **System-level** — frameworks such as **ReproZip** or **CWL** capture the
  exact files and commands a run touched, packing them into a re-runnable
  bundle.

The W3C **PROV** model gives a standard vocabulary (Entity, Activity, Agent) for
expressing this lineage so it is machine-readable and queryable. Good provenance
turns a static result into one you can interrogate, audit and trust.

**Next:** reproducibility for machine learning.
