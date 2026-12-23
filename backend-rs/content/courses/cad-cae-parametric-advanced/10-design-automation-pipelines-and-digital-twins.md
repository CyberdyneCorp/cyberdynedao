
# Design automation pipelines and digital twins

The endgame is an **automation pipeline**: CAD APIs (SOLIDWORKS API, NX Open,
Onshape FeatureScript/REST, pythonOCC) chained with a mesher, a solver and an
optimizer, orchestrated by a script or a process-integration tool (Isight,
modeFRONTIER, optiSLang). A spec goes in; a verified, optimized, documented
design comes out — with traceability for every run.

A **digital twin** extends this past delivery: the parametric+simulation model is
kept in sync with a physical asset via sensor data, so it predicts behaviour,
flags drift and guides maintenance. The model's parameters are continuously
**calibrated** to measurements, so prediction error decays as data accumulates:

```plot
{"title": "Digital-twin prediction error vs calibration data", "xLabel": "calibration updates", "yLabel": "model error (relative)", "xRange": [0, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.35*x)", "label": "error after calibration", "color": "#16a34a"}]}
```

```python
# A minimal automation pipeline: declarative stages run in order, results logged
def run_pipeline(spec):
    log = {}
    geom   = {"params": spec}                              # 1. regenerate CAD
    log["mesh"]   = max(2.0, 40.0 / spec["budget"])        # 2. choose mesh size
    log["stress"] = 200.0 / (spec["thk"] * spec["rib"])    # 3. solve (proxy)
    log["mass"]   = 0.8*spec["thk"] + 0.3*spec["rib"]
    log["ok"]     = log["stress"] <= 120.0                 # 4. check constraints
    log["geom"]   = geom
    return log                                             # 5. traceable record

print(run_pipeline({"thk": 4.0, "rib": 10.0, "budget": 20}))
```

```mermaid
flowchart LR
  SPEC["Requirements / spec"] --> CADAPI["CAD API - regenerate"]
  CADAPI --> MESH["Mesh"]
  MESH --> SOLVE["Solver"]
  SOLVE --> OPT["Optimizer (DOE + surrogate)"]
  OPT -->|"iterate"| CADAPI
  OPT --> OUT["Verified optimized design + report"]
  ASSET["Physical asset - sensors"] -->|"calibrate"| TWIN["Digital twin"]
  OUT --> TWIN
```

The result is a living, simulation-backed model: parametric in, optimized out,
and continuously validated against reality.

**Next:** check your understanding of the simulation-driven design loop.
