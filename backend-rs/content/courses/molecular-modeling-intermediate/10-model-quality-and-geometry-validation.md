
# Model quality and geometry validation

A model that minimizes to low energy can still be **physically wrong**. Validation
checks geometry against known statistics from high-resolution structures before you
trust a model.

Core checks: the **Ramachandran plot** of backbone $\phi/\psi$ angles should place
residues in favoured regions, with outliers explained; **bond lengths and angles**
should match equilibrium values within a small RMSD; **clashscore** counts severe
van der Waals overlaps (steric clashes); **rotamer outliers** flag side chains in
improbable conformations; and **chirality** and *cis/trans* peptide bonds must be
correct. Standard tools include **MolProbity**, **PROCHECK** and **WHAT_CHECK**, and
for comparing two structures the **RMSD** after superposition.

```mermaid
flowchart TB
  MODEL["Candidate model"] --> RAMA["Ramachandran favoured?"]
  MODEL --> CLASH["Clashscore (vdW overlaps)"]
  MODEL --> ROT["Rotamer outliers"]
  MODEL --> GEOM["Bond/angle RMSD"]
  RAMA --> SCORE["MolProbity score"]
  CLASH --> SCORE
  ROT --> SCORE
  GEOM --> SCORE
```

RMSD between two structures grows with atom-position differences but is reported in
ångström; small RMSD means close agreement. A simple saturating view shows how RMSD
rises and then plateaus as structures diverge:

```plot
{"title": "RMSD vs structural divergence (stylised)", "xLabel": "perturbation (relative)", "yLabel": "RMSD (A, relative)", "xRange": [0, 8], "yRange": [0, 3], "grid": true, "functions": [{"expr": "3*x/(x+2)", "label": "RMSD saturating with divergence", "color": "#16a34a"}]}
```

**Next:** test your grasp of minimization, sampling and validation.
