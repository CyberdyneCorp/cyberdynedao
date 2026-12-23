
# Integrating data and provenance pipelines

Real projects pull from many sources — Ensembl annotation, UniProt function,
AlphaFold structures, variant archives — and must **integrate** them on shared
keys. The recurring obstacle is **identifier mapping**: the same molecule wears
different accessions in each resource, so services like the **UniProt ID
mapping** tool and **bioDBnet** exist purely to translate IDs, and a mismatch
silently drops or duplicates records.

```mermaid
flowchart LR
  ENS["Ensembl gene IDs"] --> MAP["ID mapping / xrefs"]
  UP["UniProt accessions"] --> MAP
  AF["AlphaFold (by UniProt)"] --> MAP
  MAP --> JOIN["Integrated dataset"]
  JOIN --> PROV["Provenance: sources, versions, queries"]
```

Integration must be **reproducible**, so production work runs in **workflow
managers** — Nextflow, Snakemake, CWL — that declare each step's inputs,
outputs and tool versions, and capture **provenance**: which database release,
which query, which container image produced each result. This metadata is what
makes a published analysis rerunnable years later.

The cost of repeatedly re-fetching and re-joining grows with the number of
sources, which is why teams build local **data warehouses / knowledge graphs**
(e.g. RDF triple stores queried with SPARQL) that materialise the integrated
view once. The throughline of this whole track: data is only valuable when it
is **findable, queryable, versioned and reproducibly combined**.

**Next:** test your mastery of modern biological data management.
