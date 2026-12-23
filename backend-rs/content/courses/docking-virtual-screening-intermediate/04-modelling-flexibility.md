
# Modelling flexibility

Real binding involves motion. **Ligand flexibility** is now routine: torsions are
sampled during the search. **Receptor flexibility** is harder because the protein
has thousands of degrees of freedom. Several strategies exist.

**Soft docking** slightly softens the repulsive wall of the van der Waals term so
small clashes are tolerated, mimicking minor side-chain give. **Side-chain
flexibility** lets selected pocket residues sample **rotamers** from a library.
**Ensemble docking** docks against several receptor conformations — from crystal
structures, NMR models, or molecular-dynamics snapshots — and keeps the best result,
approximating **conformational selection**.

```mermaid
flowchart TB
  FLEX["Receptor flexibility"] --> SOFT["Soft docking\n(softened vdW)"]
  FLEX --> ROT["Side-chain rotamers"]
  FLEX --> ENS["Ensemble docking\n(MD/NMR snapshots)"]
```

Softening the wall changes the energy landscape: clashes that were forbidden become
merely costly, which can rescue near-correct poses but also admits false ones.

```plot
{"title": "Soft vs hard repulsive wall", "xLabel": "overlap distance", "yLabel": "repulsion energy", "xRange": [0.6, 2], "yRange": [0, 4], "grid": true, "functions": [{"expr": "(1/x)^12", "label": "hard wall", "color": "#dc2626"}, {"expr": "(1/x)^6", "label": "softened", "color": "#16a34a"}]}
```

The cost of flexibility is combinatorial: every flexible residue multiplies the
search space. Ensemble docking trades one big flexible search for several cheaper
rigid-receptor searches — often the most practical compromise.

**Next:** deciding which poses to believe.
