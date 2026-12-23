
# Structure-based (pocket-conditioned) design

**Structure-based drug design (SBDD)** conditions generation on a **protein
binding pocket**: given the 3D pocket, generate ligands that fit and bind it.
The model learns $p(\text{ligand} \mid \text{pocket})$, placing atoms inside the
cavity with favorable interactions (H-bonds, hydrophobic contacts, shape
complementarity).

Modern approaches (e.g. **Pocket2Mol**, **TargetDiff**, **DiffSBDD**) use
3D equivariant diffusion conditioned on pocket atoms, growing a ligand
atom-by-atom or denoising it inside the pocket. The conditioning is what turns a
general generator into a target-specific one.

```mermaid
flowchart LR
  POCKET["Protein pocket (3D atoms)"] --> COND["Condition the generator"]
  COND --> GEN["Pocket-conditioned diffusion"]
  GEN --> LIG["Candidate ligand in pocket"]
  LIG --> DOCK["Docking / scoring (Vina, Gnina)"]
  DOCK --> RANK["Rank by predicted affinity"]
```

Generated poses are validated by **molecular docking** (AutoDock Vina, Gnina)
and ideally by physics-based **free-energy** estimates. A core challenge is that
docking scores correlate only loosely with true binding, so high scores must be
treated as enrichment, not proof — affinity rises with good complementarity but
plateaus and is noisy, demanding wet-lab confirmation.

```plot
{"title": "Predicted binding gain vs pocket shape complementarity", "xLabel": "shape complementarity", "yLabel": "relative predicted affinity", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "predicted affinity", "color": "#2563eb"}]}
```

**Next:** optimizing many objectives at once.
