
# Where FEM is used: a first workflow

FEM is the workhorse of computational engineering: structural stress and
deflection, heat conduction, vibration and modal analysis, fluid and
electromagnetic fields, crash and forming simulation. Every analysis follows the
same three-phase workflow, and most analyst time is spent *outside* the solver.

**Pre-processing** — build/clean geometry (CAD), define material and section
properties, mesh, apply loads and boundary conditions. **Solution** — assemble and
solve $\mathbf{K}\mathbf{u}=\mathbf{F}$ (or a nonlinear / transient variant).
**Post-processing** — recover and visualise stress, strain, temperature; check
results against hand calculations and convergence.

```mermaid
flowchart LR
  CAD["CAD geometry"] --> PRE["Pre-process: mesh, materials, BCs, loads"]
  PRE --> SOLVE["Solver: K u = F"]
  SOLVE --> POST["Post-process: stress, deflection, plots"]
  POST --> V["Validate vs theory / tests"]
  V -->|"refine"| PRE
```

The cardinal rule: **a result is meaningless without validation**. Always sanity
check magnitudes (does the tip deflection match $PL^3/3EI$?), watch units, and
confirm the answer stops changing as the mesh is refined.

```plot
{"title": "Solution converges as the mesh is refined", "xLabel": "mesh refinement level", "yLabel": "computed tip deflection (mm)", "xRange": [1, 8], "yRange": [0, 12], "grid": true, "functions": [{"expr": "10 - 9*exp(-0.7*x)", "label": "approaches exact value", "color": "#16a34a"}]}
```

Popular tools: ANSYS, Abaqus, COMSOL, Nastran (commercial); CalculiX, FEniCS,
Code_Aster (open source). They differ in interface, not in the underlying method.

**Next:** the Intermediate course — element types, mapping, integration and solves.
