
# Molecules as graphs: atoms, bonds and valence

The dominant abstraction in cheminformatics is the **molecular graph**: atoms
are **vertices** (nodes) and bonds are **edges**. A vertex carries an element
(carbon, nitrogen…), a formal charge and often an explicit hydrogen count; an
edge carries a bond order (single, double, triple, aromatic). This 2D
*connection table* — the basis of the MDL **Molfile** format — ignores exact
geometry but captures connectivity, which is enough for most property
prediction.

Atoms obey **valence** rules: a neutral carbon makes four bonds, neutral
nitrogen three, oxygen two, hydrogen one. Cheminformatics toolkits exploit this
to infer **implicit hydrogens** so chemists need not draw every H. Total bond
order plus formal charge must be consistent with the element, otherwise the
molecule is rejected as chemically invalid during *sanitisation*.

```mermaid
flowchart LR
  C1[C] --- C2[C]
  C2 --- O[O]
  C1 --- H1[H implicit]
  C2 --- H2[H implicit]
```

Because a molecule is a graph, two seemingly different drawings can be the
**same** structure (graph isomorphism), and substructure search becomes the
**subgraph isomorphism** problem. Treating chemistry as graph theory lets us
reuse decades of algorithms for matching, traversal and hashing.

As molecules grow, the number of distinct atom environments grows roughly
linearly with atom count, which matters for how fingerprints scale.

```plot
{"title": "Atom environments vs molecule size", "xLabel": "heavy atoms", "yLabel": "distinct environments", "xRange": [0, 40], "yRange": [0, 40], "grid": true, "functions": [{"expr": "x", "label": "~linear growth", "color": "#2563eb"}]}
```

**Next:** writing molecules as text with SMILES.
