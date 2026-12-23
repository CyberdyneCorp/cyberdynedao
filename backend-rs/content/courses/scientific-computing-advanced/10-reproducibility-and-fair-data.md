# Reproducibility and FAIR data

The point of every preceding tool is **reproducibility**: another scientist
(including future-you) should be able to regenerate your results exactly. This
demands more than code — it requires capturing *code + environment + data +
provenance* together.

A robust reproducible project bundles:

- **Code** under Git, tagged at the published version.
- **Environment** pinned (`environment.yml` and/or a container image digest).
- **Workflow** as a Snakemake/Nextflow DAG that runs end to end.
- **Data** archived with stable identifiers (DOIs via Zenodo, accessions in
  SRA/ENA, GEO).

The community standard for data is **FAIR**: **F**indable, **A**ccessible,
**I**nteroperable, **R**eusable — persistent IDs, open protocols, standard
formats (FASTQ, BAM, VCF), and rich metadata. Workflow managers also emit
**provenance**: which inputs, parameters and software versions produced each
output, so any result is traceable.

```mermaid
flowchart LR
    DATA[FAIR data + DOI] --> WF[versioned workflow]
    ENV[pinned container] --> WF
    CODE[Git-tagged code] --> WF
    WF --> RES[results + provenance]
    RES --> PUB[publication + archive]
```

Reproducibility is not bureaucracy; it is what makes a computational result
*science* rather than an anecdote, and it lets the field build cumulatively.

**Next:** check your knowledge.
