# Cleaning and curating chemical data

Raw bioactivity data is noisy. **Curation** is unglamorous but decisive — a
sloppy dataset poisons every model trained on it. The standard steps:

- **Standardize structures**: neutralize charges, remove salts and solvents,
  pick a canonical tautomer (RDKit's standardizer is the common tool).
- **Deduplicate**: the same compound measured many times must be merged; if
  values disagree wildly across assays, the measurement is unreliable.
- **Filter by assay quality**: keep a single, comparable assay type; mixing
  IC50 from different protocols introduces systematic offsets.
- **Flag outliers and PAINS**: pan-assay interference compounds give false
  positives and should be quarantined, not trusted.

```mermaid
flowchart LR
  Raw[Raw records] --> Std[Standardize structures]
  Std --> Dedup[Deduplicate + aggregate]
  Dedup --> QC[Assay-type filter]
  QC --> PAINS[Flag PAINS / outliers]
  PAINS --> Clean[Clean dataset]
```

A well-curated set typically loses a meaningful fraction of raw records — that
loss is a feature, not a failure. Document every filter so the pipeline is
reproducible.

```plot
{"title": "Records retained as curation tightens", "xLabel": "curation strictness", "yLabel": "fraction retained", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "retained", "color": "#2563eb"}]}
```

**Next:** turning molecules into numbers a model can read.
