
# From clicks to reproducible workflows

Pointing and clicking through a web portal does not scale and is not
reproducible: nobody can rerun your mouse. The first step toward data
*management* is replacing manual downloads with **scripted, recorded**
retrieval. NCBI exposes **E-utilities** (`esearch`, `efetch`, `elink`) as URL
endpoints; UniProt, the PDB and Ensembl offer REST APIs; and libraries like
**Biopython** wrap them so a few lines fetch exactly the records your analysis
declares.

```mermaid
flowchart LR
  SCRIPT["Versioned script"] --> API["E-utilities / REST API"]
  API --> RAW["Raw records (FASTA/GenBank)"]
  RAW --> PROC["Parse & analyse"]
  PROC --> OUT["Results + provenance log"]
```

Reproducibility rests on a few habits: pin **versioned accessions**, record the
**database release** you queried, save the **exact query string**, and store the
raw downloads alongside results so the pipeline can be rerun. As datasets grow,
the cost of a naive linear scan over flat files grows with them — which is why
the next course moves data into indexed, queryable databases.

```plot
{"title": "Cost of scanning flat files vs dataset size", "xLabel": "records (millions)", "yLabel": "scan time (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "linear scan O(n)", "color": "#2563eb"}]}
```

**Next:** test your grasp of the data landscape.
