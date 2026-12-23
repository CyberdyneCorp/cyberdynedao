
# Post-translational modifications & phosphoproteomics

Proteoform diversity comes largely from **post-translational modifications
(PTMs)** — covalent changes that switch activity, localization and interactions.
Phosphorylation, acetylation, ubiquitination and glycosylation each shift a
residue mass by a characteristic amount, which MS detects as a **variable
modification**: phospho adds $+79.966\,\text{Da}$ (HPO$_3$), acetyl $+42.011$.

```mermaid
flowchart LR
  A["Digest"] --> B["Enrich modified peptides"]
  B --> C["IMAC / TiO2 for phospho"]
  C --> D["LC-MS/MS"]
  D --> E["Search with variable mod"]
  E --> F["Localize site (e.g. Ascore)"]
```

Modified peptides are rare, so **enrichment** is essential — **IMAC** or
**TiO$_2$** for phosphopeptides, antibodies for acetyl-lysine, lectins for
glycopeptides. The hard problem is **site localization**: a peptide with three
serines may carry the phosphate on any one. Tools compute a localization
probability (Ascore, PTM-Score) from the presence of **site-determining**
fragment ions that distinguish the isoforms. A site is confidently localized when
its probability exceeds ~0.75:

```plot
{"title": "Site-localization confidence vs score", "xLabel": "localization score", "yLabel": "P(correct site)", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "localization probability", "color": "#2563eb"}]}
```

Phosphoproteomics maps signaling networks; combined with kinase-substrate
databases it reconstructs which pathways are active in a condition.

**Next:** moving from proteins to small molecules — metabolomics.
