
# Druggability and pocket assessment

Disease-relevance is necessary but not sufficient: we must be able to *engage*
the target. **Druggability** asks whether a molecule of the intended modality can
bind with useful affinity and selectivity. For small molecules this hinges on the
existence of a suitable **binding pocket**.

Structure-based methods (using PDB structures or AlphaFold models) detect and
score cavities: **fpocket**, **SiteMap** and **DoGSiteScorer** measure pocket
volume, depth, enclosure and hydrophobicity, yielding a druggability score. A
pocket that is too shallow, too polar, or too flat (typical of protein–protein
interfaces) is "undruggable" by conventional small molecules.

```mermaid
flowchart LR
  STRUCT["3D structure (PDB / AlphaFold)"] --> POCK["Pocket detection (fpocket)"]
  POCK --> DESC["Descriptors: volume, hydrophobicity, enclosure"]
  DESC --> SCORE["Druggability score"]
  SCORE --> CALL{"Druggable?"}
  CALL -->|yes| SM["Small-molecule campaign"]
  CALL -->|no| ALT["Biologic / PROTAC / undruggable"]
```

Sequence- and ligand-based evidence complements structure: membership in a
historically tractable class (kinase, GPCR), existing chemical matter in
**ChEMBL**, and **ligandability** from fragment screens. Ligand efficiency —
binding energy per heavy atom — guides whether a pocket yields efficient
chemistry. Binding free energy relates to affinity logarithmically,
$\Delta G = -RT \ln(1/K_d)$, so each order-of-magnitude gain in potency adds a
roughly constant increment of free energy.

```plot
{"title": "Binding free energy vs affinity (log relationship)", "xLabel": "affinity 1/Kd (relative)", "yLabel": "binding free energy magnitude |dG|", "xRange": [1, 10], "yRange": [0, 3], "grid": true, "functions": [{"expr": "log(x)", "label": "|dG| ~ ln(1/Kd)", "color": "#16a34a"}]}
```

**Next:** combining all the evidence into a score.
