
# Visualizing molecules

A model is only useful if you can **see** it. Molecular viewers read coordinate
files and render atoms and bonds, letting you rotate, slice and color structures
to reason about geometry and interactions. Popular tools include **PyMOL**,
**VMD**, **ChimeraX**, and browser libraries such as **3Dmol.js** and **NGL**.

Different **representations** answer different questions. **Ball-and-stick** and
**stick** show covalent connectivity; **space-filling (CPK)** uses van der Waals
radii to reveal shape and packing; **cartoon/ribbon** abstracts a protein backbone
into helices and sheets so the fold is legible; **surface** views (molecular or
solvent-accessible) expose pockets and electrostatics. Coloring **by element**, **by
secondary structure**, or **by a property** (charge, B-factor, hydrophobicity)
turns numbers into intuition.

```mermaid
flowchart TB
  COORD["Coordinate file"] --> VIEW["Molecular viewer"]
  VIEW --> BS["Ball-and-stick / stick"]
  VIEW --> CPK["Space-filling (CPK)"]
  VIEW --> CART["Cartoon / ribbon"]
  VIEW --> SURF["Surface (SASA / molecular)"]
  SURF --> POCK["Reveals binding pockets"]
```

A practical detail: the **solvent-accessible surface area (SASA)** grows with
molecular size but more slowly than volume, because surface scales sub-linearly with
the number of atoms. A saturating curve captures this diminishing exposure per atom:

```plot
{"title": "Exposed surface per atom (stylised)", "xLabel": "buried-core fraction", "yLabel": "relative exposed surface", "xRange": [0, 6], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating surface exposure", "color": "#2563eb"}]}
```

**Next:** test your grasp of coordinates, energy and force fields.
