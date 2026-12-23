
# Pathways and biological context

A single differentially expressed gene is hard to interpret; a *coordinated*
change across a **pathway** is far more convincing. Pathways are curated sets of
genes/proteins that act together — signalling cascades, metabolic routes, immune
programmes. Resources like **KEGG**, **Reactome** and the **Gene Ontology (GO)**
encode this knowledge.

**Enrichment analysis** asks: among my list of candidate genes, is any pathway
over-represented relative to chance? The classic test is a hypergeometric /
Fisher's exact test comparing the overlap between my gene list and a pathway to
what random sampling would give.

```mermaid
flowchart LR
  GENES["Candidate gene list"] --> MAP["Map to pathway sets (KEGG/Reactome/GO)"]
  MAP --> TEST["Over-representation test"]
  TEST --> RANK["Enriched pathways ranked by p / FDR"]
  RANK --> CTX["Biological hypothesis"]
```

Enrichment turns a flat gene list into mechanism: if oxidative-phosphorylation
genes are enriched, mitochondrial metabolism is implicated, and proteins in that
pathway become target candidates. Statistical significance climbs sharply as the
observed overlap exceeds the expected overlap — a saturating gain in confidence.

```plot
{"title": "Enrichment confidence vs observed/expected overlap", "xLabel": "observed / expected overlap ratio", "yLabel": "relative confidence (-log10 p, scaled)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(2/x)^2)", "label": "confidence", "color": "#16a34a"}]}
```

**Next:** the basics of how drugs bind targets.
