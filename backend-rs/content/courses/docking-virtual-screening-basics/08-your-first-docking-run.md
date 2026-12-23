
# Your first docking run

A basic docking workflow has a few well-defined stages. **Prepare the receptor**:
remove crystallographic water (unless functionally important), add hydrogens,
assign protonation states and partial charges. **Prepare the ligand**: build a
sensible 3D conformer, set protonation and tautomer states, and mark rotatable
bonds. **Define the search box** around the binding site. **Dock**: the engine
samples poses and scores them. **Inspect**: look at the top-ranked poses and the
interactions they make.

```mermaid
flowchart LR
  REC["Prepare receptor"] --> BOX["Define search box"]
  LIG["Prepare ligand"] --> DOCK["Dock: sample + score"]
  BOX --> DOCK
  DOCK --> POSES["Ranked poses"]
  POSES --> INSPECT["Inspect interactions"]
```

Popular open tools illustrate the field: **AutoDock** and **AutoDock Vina** are
widely used and free; **DOCK**, **rDock**, **Glide** (commercial) and **GOLD** are
other established engines. They differ in their search algorithm and scoring
function, but share this overall shape.

A key habit from day one is **validation by re-docking**: take a ligand whose bound
structure is known, remove it, dock it back, and check the RMSD of the top pose. If
the engine cannot reproduce a known binding mode, you cannot trust its predictions
for unknown ligands.

```plot
{"title": "Re-docking success vs RMSD cutoff (illustrative)", "xLabel": "RMSD cutoff (Angstrom)", "yLabel": "fraction recovered", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(1.5/x)^4)", "label": "cumulative success", "color": "#2563eb"}]}
```

**Next:** the Intermediate course — scoring functions and search algorithms in
depth.
