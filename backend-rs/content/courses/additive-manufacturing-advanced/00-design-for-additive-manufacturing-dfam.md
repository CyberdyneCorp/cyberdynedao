
# Design for additive manufacturing (DfAM)

**DfAM** turns AM's freedoms into better parts instead of just printing existing
designs. The core ideas: **consolidate** assemblies into one printed part,
**lightweight** with lattices and topology optimization, exploit **complex
internal channels** (conformal cooling), and design **with** the process
constraints (overhangs, supports, minimum walls, anisotropy).

```mermaid
flowchart TB
  REQ["Functional requirements + loads"] --> CONS["Consolidate parts"]
  CONS --> TOPO["Topology optimization / generative design"]
  TOPO --> LAT["Lattices / TPMS infill"]
  LAT --> CONSTR["Apply AM constraints (overhang, min wall, supports)"]
  CONSTR --> VAL["Simulate -> validate -> print"]
```

A guiding metric is the **buy-to-fly ratio** (raw material per finished part):
machined aerospace brackets can exceed 10-20:1, while AM near-net shapes approach
1-2:1, saving cost and weight. Part-count consolidation compounds the savings —
fewer fasteners, joints and inspection steps:

```plot
{"title": "Relative assembly cost vs part count", "xLabel": "number of consolidated parts", "yLabel": "relative assembly cost", "xRange": [1, 20], "yRange": [0, 22], "grid": true, "functions": [{"expr": "1.1*x", "label": "cost ~ part count + interfaces", "color": "#2563eb"}]}
```

Design rules to internalize: minimum wall ~0.4-1.0 mm, self-supporting overhangs
above ~45°, bridge/hole limits, escape holes for trapped powder, and orienting
critical stresses **within** layers (not across them).

**Next:** lattice and TPMS structures for lightweight, tunable parts.
