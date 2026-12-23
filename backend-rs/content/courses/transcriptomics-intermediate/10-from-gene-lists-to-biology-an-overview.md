
# From gene lists to biology: an overview

A DE analysis yields a list of significant genes — but a list is not an
explanation. The next step is to ask **what those genes have in common**:
shared pathways, functions or regulators.

Two broad strategies exist. **Over-representation analysis (ORA)** takes your
significant gene set and asks, via a **hypergeometric / Fisher's exact test**,
whether any annotated category (a **GO term** or **KEGG pathway**) appears more
often than expected by chance. **Gene set enrichment analysis (GSEA)** instead
uses the **whole ranked list** and detects categories whose genes cluster toward
the top or bottom, catching coordinated but individually modest changes.

```mermaid
flowchart LR
  DE["DE gene list / ranked list"] --> ORA["ORA: hypergeometric on significant set"]
  DE --> GSEA["GSEA: enrichment on full ranking"]
  ORA --> PATH["Enriched GO / KEGG terms"]
  GSEA --> PATH
  PATH --> BIO["Biological interpretation"]
```

ORA's significance depends on the overlap between your gene set and a pathway; as
the overlap grows, the enrichment p-value falls sharply (more $-\log_{10}$
significance):

```plot
{"title": "Enrichment significance rises with pathway overlap", "xLabel": "genes overlapping a pathway", "yLabel": "enrichment significance (-log10 p)", "xRange": [0, 10], "yRange": [0, 6], "grid": true, "functions": [{"expr": "0.6*x", "label": "-log10 p", "color": "#16a34a"}]}
```

**Next:** check your understanding of quantitative RNA-seq.
