
# The binding site and the pose

Docking happens inside a defined region of the protein, the **binding site** (or
**pocket**), usually a concave cavity lined with residues that contact the ligand.
For an enzyme this is often the **active site**; for a receptor it may be an
**orthosteric** site (where the natural ligand binds) or an **allosteric** site
elsewhere on the protein.

A **pose** is one candidate placement of the ligand in the pocket: its position,
orientation and internal conformation. Docking generates many poses and tries to
identify the one closest to reality — the **binding mode**. We measure how close a
predicted pose is to a known crystal pose with the **root-mean-square deviation**
of atomic positions:

$$\text{RMSD} = \sqrt{\frac{1}{N}\sum_{i=1}^{N}\,\lVert \mathbf{r}_i - \mathbf{r}_i^{ref}\rVert^2}$$

A pose with $\text{RMSD} < 2\,\text{Å}$ from the experimental structure is the usual
threshold for "correct".

```mermaid
flowchart LR
  POCKET["Binding pocket\n(cavity + residues)"] --> POSE["Pose:\nposition + orientation + conf."]
  POSE --> RMSD["RMSD vs crystal pose"]
  RMSD --> OK["< 2 Å = correct"]
```

Where is the pocket? Sometimes it is obvious from a bound ligand in the crystal
structure; otherwise **pocket-detection** tools (geometry- or energy-based) propose
candidate cavities. Defining the search region — a box or sphere around the site —
is the first practical step of any docking run.

```plot
{"title": "Pose 'quality' falls with RMSD from the true pose", "xLabel": "RMSD (Angstrom)", "yLabel": "relative quality", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "quality ~ exp(-RMSD)", "color": "#2563eb"}]}
```

**Next:** why ligands are flexible and what that does to the search.
