
# Bioconductor and S4 data containers

**Bioconductor** is a curated ecosystem of >2000 R packages for genomics,
installed via `BiocManager::install()` and released on a coordinated schedule so
packages interoperate. Its data is organised into **S4** objects — formal classes
with typed **slots** (accessed with `@` or, better, accessor functions) — that
keep an assay matrix and its metadata bound together.

The workhorse container is **SummarizedExperiment**: an `assay` matrix (genes x
samples), `rowData` (feature annotation), and `colData` (sample metadata).

```r
library(SummarizedExperiment)
se <- SummarizedExperiment(
  assays = list(counts = count_matrix),
  colData = sample_info
)
assay(se)[1:3, 1:3]
colData(se)$condition
```

```mermaid
flowchart TB
  A[SummarizedExperiment] --> B[assay: counts genes x samples]
  A --> C[rowData: gene annotation]
  A --> D[colData: sample metadata]
  B --> E[DESeq2 / edgeR]
```

Because data and metadata travel together, subsetting `se[, se$condition ==
"treat"]` keeps everything aligned — a guard against the sample-mixup errors that
plague spreadsheet workflows.

**Next:** the RNA-seq differential-expression workflow.
