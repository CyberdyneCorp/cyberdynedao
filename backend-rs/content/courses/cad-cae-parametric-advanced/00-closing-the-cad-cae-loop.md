
# Closing the CAD-CAE loop

**Simulation-driven design** turns the CAD model into a variable in an automated
loop: a script sets parameters, regenerates geometry, meshes, solves, reads a
response, and decides the next set of parameters. The human states *what* to
optimize; the loop searches *how*.

The core abstraction is a **black-box function** $y = f(\mathbf{x})$ mapping
design variables $\mathbf{x}$ (dimensions, thicknesses, angles) to performance
metrics $y$ (mass, stress, frequency, drag). Each evaluation is one full
CAD-mesh-solve cycle, so evaluations are *expensive* — the central challenge of
the field.

```mermaid
flowchart LR
  X["Design variables x"] --> CAD["Regenerate CAD"]
  CAD --> MESH["Mesh"]
  MESH --> SOLVE["FEA / CFD solve"]
  SOLVE --> Y["Response y = f(x)"]
  Y --> OPT["Optimizer / sampler"]
  OPT -->|"next x"| X
```

A well-driven loop converges the objective toward an optimum over iterations:

```plot
{"title": "Objective vs optimization iteration (driven CAD-CAE loop)", "xLabel": "iteration", "yLabel": "objective (relative, lower better)", "xRange": [0, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "objective convergence", "color": "#dc2626"}]}
```

```python
# Skeleton of a closed-loop driver (CAD/CAE calls stubbed as a cheap proxy)
def evaluate(x):                          # x = [thickness, rib_height]
    mass   = 0.8*x[0] + 0.3*x[1]          # proxy for solver-reported mass
    stress = 200.0 / (x[0]*x[1] + 1e-6)   # proxy for peak stress
    return mass, stress

def feasible(x):
    _, stress = evaluate(x)
    return stress <= 120.0                # constraint from the solver

best = min((x for x in [[3,10],[4,8],[5,12]] if feasible(x)),
           key=lambda x: evaluate(x)[0])
print(best, [round(v,1) for v in evaluate(best)])
```

**Next:** sampling the design space efficiently with design of experiments.
