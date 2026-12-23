
# What is generative mechanical design?

**Generative design** lets the computer propose part geometry from goals and
constraints rather than from a designer sketching features. You specify *where
loads enter*, *where the part is bolted down*, *what space it may occupy*, and
*what to minimise* (usually mass). An optimizer then carves material away from
the regions that carry little load, leaving an efficient, often organic shape.

The umbrella covers two related ideas. **Topology optimization** decides the best
material layout inside a fixed design space. **Generative design** (as marketed by
Fusion 360, nTop, Ansys) wraps that with multiple load cases, manufacturing
constraints and an outcome explorer that returns several candidates.

```mermaid
flowchart LR
  BRIEF["Design brief"] --> REQ["Requirements + load cases"]
  REQ --> SPACE["Design space + keep-out zones"]
  SPACE --> OPT["Topology / generative optimizer"]
  OPT --> CAND["Candidate geometries"]
  CAND --> FEA["FEA validation"]
  FEA --> DFAM["Design for additive manufacturing"]
  DFAM --> PRINT["Printed part"]
```

The payoff is **specific stiffness** — stiffness per unit mass. An optimized
bracket can match the original's deflection at a fraction of the weight, because
material sits only where the load path needs it.

**Next:** turning a vague brief into precise requirements.
