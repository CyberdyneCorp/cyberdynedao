
# Scaffolds, privileged structures and macrocycles

The **scaffold** is a molecule's core framework, presenting substituents in a
fixed 3D arrangement. Some scaffolds — **privileged structures** like the
benzodiazepine, indole, biphenyl, and 2-aminopyrimidine cores — recur across many
drug classes because they bind diverse targets productively.

Strategic moves on the scaffold:

- **Rigidification** — locking a flexible chain into a ring pays back entropy on
  binding, raising affinity and selectivity (conformational restriction).
- **Scaffold hopping** — replacing the core with a topologically distinct one
  that keeps the pharmacophore, to escape patents or fix properties.
- **Fraction sp³ (Fsp³)** — adding three-dimensionality (more sp³ carbons,
  fewer flat aromatics) improves solubility and success rates ("escape from
  flatland").

**Macrocycles** (rings ≥ 12 atoms) sit in *beyond-Rule-of-Five* space yet can be
orally active: they bind large, flat protein–protein interfaces and, through
intramolecular H-bonds, can shield polarity to stay permeable. Rigidifying a
ligand reduces the entropic penalty of binding, so affinity (lower binding
free energy) improves as flexible rotatable bonds are removed:

```plot
{"title": "Binding free energy improves with rigidification", "xLabel": "rotatable bonds removed", "yLabel": "binding dG (relative, lower=better)", "xRange": [0, 6], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "dG (more negative)", "color": "#dc2626"}]}
```

```mermaid
flowchart TB
  SC["Scaffold"] --> PRIV["Privileged structures (benzodiazepine, indole)"]
  SC --> RIG["Rigidification (entropy payback)"]
  SC --> HOP["Scaffold hopping"]
  SC --> MAC["Macrocycles (bRo5, PPI targets)"]
```

**Next:** modalities beyond classic reversible binders.
