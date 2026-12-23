
# Pharmacophore modeling

A **pharmacophore** is the abstract spatial arrangement of **features** required
for a molecule to interact with a target — not specific atoms, but the *pattern*
of an H-bond donor here, an aromatic ring there, a hydrophobic group at a defined
distance. The IUPAC definition emphasizes it is the ensemble of steric and
electronic features needed to trigger (or block) the biological response.

Models are built two ways. **Ligand-based** pharmacophores align several known
actives (e.g. with Catalyst/HypoGen, PHASE, or LigandScout) and extract the
common feature geometry. **Structure-based** pharmacophores read the features
directly from a protein-ligand complex or an apo binding site.

A finished model is a set of feature spheres with **distance and angle
constraints** plus optional **exclusion volumes** marking forbidden space. As the
geometric tolerance on those constraints tightens, the query becomes more
selective and matches fewer molecules:

```plot
{"title": "Database hits vs pharmacophore match tolerance", "xLabel": "match tolerance (A)", "yLabel": "fraction of database matching", "xRange": [0, 4], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1 - exp(-1.2*x)", "label": "hit fraction", "color": "#16a34a"}]}
```

```mermaid
flowchart TB
  PH["Pharmacophore model"] --> LB["Ligand-based: align actives"]
  PH --> SB["Structure-based: from complex/site"]
  LB --> FEAT["Features: HBD, HBA, aromatic, hydrophobic, charge"]
  SB --> FEAT
  FEAT --> CONS["Distances, angles, exclusion volumes"]
```

**Next:** using a pharmacophore to screen virtual libraries.
