
# Scoring functions and their limits

Docking poses a ligand in the pocket and ranks poses with a fast **scoring
function**. Three families dominate:

- **Force-field based** — sum MM van der Waals and electrostatic terms (e.g.
  DOCK, GOLD's GoldScore).
- **Empirical** — weighted sums of physically motivated terms (H-bonds,
  hydrophobic contacts, rotatable-bond penalty) fitted to known affinities
  (e.g. ChemScore, Glide SP/XP).
- **Knowledge-based** — statistical potentials from observed contact frequencies
  in the PDB (e.g. DrugScore, PMF).

```mermaid
flowchart LR
  P["Ligand pose"] --> FF["Force-field score"]
  P --> EMP["Empirical score (fitted terms)"]
  P --> KB["Knowledge-based potential"]
  FF --> R["Rank / select pose"]
  EMP --> R
  KB --> R
```

Scoring functions are good at **pose prediction** but notoriously weak at
**affinity ranking**: they neglect entropy, treat solvent crudely and use a
single conformation. Correlation with experiment is often modest. This gap
motivates rescoring with end-point methods (MM/PBSA) and the rigorous free-energy
methods of the Advanced course.

```plot
{"title": "Idealised score vs measured affinity (weak correlation)", "xLabel": "docking score (arb.)", "yLabel": "measured pKd", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "0.5*x + 2", "label": "noisy trend", "color": "#dc2626"}]}
```

**Next:** end-point methods that add solvent physics.
