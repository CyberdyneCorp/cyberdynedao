
# The practical CFD workflow end to end

Production CFD is a disciplined pipeline, not a single solve. The standard stages:

1. **Define** the question and the quantity of interest (drag, $\Delta p$, heat
   load) and target accuracy.
2. **Geometry prep / CAD cleanup** — defeature, close gaps, extract the fluid
   volume.
3. **Mesh** — sizing, prism layers for target $y^+$, quality checks.
4. **Physics setup** — fluid properties, turbulence model, BCs, schemes.
5. **Solve** — initialise, ramp, monitor residuals and quantities of interest.
6. **Verify & validate** — mesh independence (GCI), compare to data.
7. **Post-process** — fields, integrals, reports.

A common failure is skipping mesh independence and trusting the first run. Good
practice: monitor a quantity of interest live, not just residuals.

```mermaid
flowchart LR
  Q["Define question + QoI"] --> G["CAD cleanup / fluid volume"]
  G --> M["Mesh + y+ check"]
  M --> P["Physics: model, BCs, schemes"]
  P --> S["Solve + monitor"]
  S --> V["Verify (GCI) + validate"]
  V --> PP["Post-process + report"]
  V -->|not converged| M
```

```plot
{"title": "Live monitor: drag converging while residuals drop", "xLabel": "iteration", "yLabel": "drag coefficient C_D", "xRange": [0, 12], "yRange": [0.2, 0.6], "grid": true, "functions": [{"expr": "0.32 + 0.25*exp(-0.4*x)", "label": "C_D settling to ~0.32", "color": "#16a34a"}]}
```

```python
# A workflow as an ordered checklist a script might enforce
stages = ["define", "cad_cleanup", "mesh", "yplus_check",
          "physics_setup", "solve", "mesh_independence", "validate", "report"]
done = {s: False for s in stages}
def can_run(stage):
    i = stages.index(stage)
    return all(done[s] for s in stages[:i])
print("can run 'solve' before mesh?", can_run("solve"))   # False
```

**Next:** running big cases fast — HPC and parallel scaling.
