
# Substructure search and SMARTS

**Substructure search** asks: does molecule M contain pattern P? Formally this
is the **subgraph isomorphism** problem, which is NP-hard in general but fast in
practice on small molecular graphs using backtracking matchers (the
Ullmann/VF2 algorithms). It powers "find all molecules with a sulfonamide" type
queries.

Patterns are written in **SMARTS**, a query language that extends SMILES with
wildcards and logic. Examples: `[#6]` any carbon, `[!#1]` any non-hydrogen,
`[O;H1]` an oxygen with exactly one hydrogen, `c1ccccc1` a benzene ring, and
`[CX3](=O)[OX2H1]` a carboxylic acid. SMARTS expresses atom and bond
*constraints*, not a concrete molecule.

```mermaid
flowchart LR
  A[SMARTS pattern] --> B[Query graph]
  C[Database molecule] --> D[Target graph]
  B & D --> E[Subgraph isomorphism VF2]
  E --> F{Match?}
```

To avoid running an expensive subgraph match on every record, databases use a
**fingerprint screen** first: a candidate can match only if every bit set by
the query is also set in the molecule (a necessary condition). This cheap
filter discards most non-matches, so the costly VF2 step runs on a small
survivor set — search time per query drops sharply as the screen gets more
selective.

```plot
{"title": "Search cost vs screen selectivity", "xLabel": "screen strength", "yLabel": "relative match cost", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "candidates remaining", "color": "#dc2626"}]}
```

**Next:** predicting properties with QSAR.
