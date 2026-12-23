
# Drug targets and druggability

Most marketed drugs act on a handful of protein families: **enzymes** (e.g.
kinases, proteases, HMG-CoA reductase), **G-protein-coupled receptors (GPCRs)**,
**ion channels** and **nuclear receptors**. A useful target must be both
**disease-relevant** (modulating it changes the disease) and **druggable** — it
must possess a binding pocket that a small molecule can occupy with high
affinity and selectivity.

**Druggability** depends on the geometry and chemistry of the binding site: a
well-defined, partly hydrophobic concave pocket of moderate size is ideal.
Flat protein-protein interfaces are notoriously hard. Tools such as fpocket,
SiteMap and DoGSiteScorer estimate pocket volume, enclosure and hydrophobicity
to score druggability before any chemistry begins.

```mermaid
flowchart TB
  TGT["Candidate target"] --> DR{"Disease-relevant?"}
  DR -->|no| REJ["Reject"]
  DR -->|yes| DG{"Druggable pocket?"}
  DG -->|no| REJ
  DG -->|yes| SEL{"Achievable selectivity?"}
  SEL -->|yes| GO["Validated target"]
```

Target validation uses genetics (knockouts, GWAS), chemical probes and clinical
evidence. A target's **expression** or activity often rises with disease
severity, motivating its modulation:

```plot
{"title": "Target activity vs disease severity", "xLabel": "disease severity", "yLabel": "relative target activity", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturating rise", "color": "#dc2626"}]}
```

**Next:** how a drug actually binds its target.
