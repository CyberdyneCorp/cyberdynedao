
# SMILES: writing molecules as text

**SMILES** (Simplified Molecular-Input Line-Entry System) encodes a molecular
graph as a compact ASCII string by walking the graph and writing atoms in
order. Organic-subset atoms (B, C, N, O, P, S, F, Cl, Br, I) need no brackets;
anything else, or any atom with a charge or non-default hydrogen count, uses
brackets like `[NH4+]` or `[O-]`.

Core syntax:

- **Atoms**: `C`, `N`, `O`; lowercase `c`, `n`, `o` mean **aromatic**.
- **Bonds**: `-` single (default), `=` double, `#` triple, `:` aromatic.
- **Branches**: parentheses, e.g. `CC(=O)O` is acetic acid.
- **Rings**: matching digits open and close a ring bond, e.g. benzene is
  `c1ccccc1`.

Worked examples: water `O`, ethanol `CCO`, carbon dioxide `O=C=O`, acetic acid
`CC(=O)O`, and caffeine `Cn1cnc2c1c(=O)n(C)c(=O)n2C`.

```mermaid
flowchart LR
  A["SMILES string 'CCO'"] --> B[Parser]
  B --> C[Molecular graph]
  C --> D[Atoms: C,C,O + implicit H]
```

SMILES is **non-unique**: ethanol is `CCO` or `OCC`. The same molecule has many
valid strings, which is why a *canonical* form is needed before strings can be
compared — the subject of the next lesson. SMILES remains the workhorse format
because it is human-readable, line-oriented and trivially stored in a database
column.

**Next:** making SMILES unique with canonicalisation.
