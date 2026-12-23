
# Speciation and reproductive isolation

Under the **biological species concept**, species are groups that actually or
potentially interbreed and are **reproductively isolated** from other such
groups. **Speciation** is the evolution of that isolation, built from
**prezygotic barriers** (habitat, temporal, behavioural, mechanical, gametic) and
**postzygotic barriers** (hybrid inviability, sterility, breakdown).

```mermaid
flowchart TB
  POP["Ancestral population"] --> ALLO["Allopatric: geographic split"]
  POP --> SYM["Sympatric: same area, niche/host shift"]
  ALLO --> DIV["Divergence by drift + selection"]
  SYM --> DIV
  DIV --> ISO["Reproductive isolation -> two species"]
```

**Allopatric** speciation, the commonest mode, begins with a geographic barrier;
isolated populations diverge by drift and divergent selection until isolation is
complete even on secondary contact. **Sympatric** speciation occurs without
geographic separation — via polyploidy (instant in plants) or host shifts.
Reinforcement can then strengthen prezygotic isolation. As lineages diverge, the
probability that hybrids are viable and fertile declines with genetic distance,
producing the empirical rise of reproductive isolation with divergence time.

```plot
{"title": "Reproductive isolation accumulating with divergence", "xLabel": "genetic distance (relative)", "yLabel": "reproductive isolation", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.4*x)", "label": "isolation index", "color": "#16a34a"}]}
```

**Next:** predicting the response to selection quantitatively.
