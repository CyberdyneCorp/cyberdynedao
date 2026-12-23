
# Atomic coordinates and molecular representations

To model a molecule we first describe **where its atoms are**. The simplest
representation is a list of **Cartesian coordinates**: for each atom an element
symbol and an $(x, y, z)$ position, usually in **ångström** ($1\,\text{Å} =
10^{-10}\,\text{m}$). A molecule of $N$ atoms therefore lives in a $3N$-dimensional
configuration space.

Common file formats encode this differently. **XYZ** is a bare element-and-coordinate
list. **PDB** (Protein Data Bank) adds residue names, chain ids and atom names so
biomolecules can be interpreted. **MOL/SDF** and **MOL2** add explicit **bonds**
and **bond orders**, which small-molecule modeling needs. An alternative is the
**Z-matrix** (internal coordinates): each atom is placed by a bond length, a bond
angle and a dihedral relative to atoms already placed.

```mermaid
flowchart LR
  ATOMS["Atoms: element + (x,y,z)"] --> XYZ["XYZ: coords only"]
  ATOMS --> PDB["PDB: + residues/chains"]
  ATOMS --> SDF["SDF/MOL2: + bonds & orders"]
  ATOMS --> ZMAT["Z-matrix: bond/angle/dihedral"]
```

Cartesian and internal coordinates each have uses: Cartesians are simple for
simulation, while internals make it natural to scan a single torsion. Converting
between them is routine. The total atom count grows the cost of everything we do
later, so size matters from the start:

```plot
{"title": "Configuration-space dimension vs atom count", "xLabel": "atoms N", "yLabel": "degrees of freedom (3N)", "xRange": [0, 20], "yRange": [0, 60], "grid": true, "functions": [{"expr": "3*x", "label": "3N Cartesian DOF", "color": "#2563eb"}]}
```

**Next:** the energy landscape that ranks one geometry against another.
