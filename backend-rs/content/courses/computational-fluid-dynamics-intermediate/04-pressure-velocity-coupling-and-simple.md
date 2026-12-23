
# Pressure-velocity coupling and SIMPLE

In incompressible flow there is **no explicit equation for pressure** — continuity
$\nabla\cdot\mathbf{u}=0$ is a constraint, not an evolution equation. Pressure
acts as the field that enforces it. The momentum and continuity equations are
therefore **coupled** and must be solved together.

The **SIMPLE** algorithm (Semi-Implicit Method for Pressure-Linked Equations,
Patankar & Spalding 1972) breaks the deadlock iteratively:

1. Solve momentum with a guessed pressure $p^*$ -> intermediate velocity
   $\mathbf{u}^*$ (does not satisfy continuity).
2. Derive a **pressure-correction** equation from the continuity defect and solve
   it for $p'$.
3. **Correct** velocity and pressure: $p=p^*+\alpha_p p'$, update $\mathbf{u}$.
4. Repeat until the mass imbalance vanishes.

Variants: **SIMPLEC**, **PISO** (extra correctors, good for transient) and
**coupled** solvers that solve momentum and continuity in one matrix.

```mermaid
flowchart LR
  G["Guess p*"] --> MOM["Solve momentum -> u*"]
  MOM --> PC["Pressure-correction p'"]
  PC --> COR["Correct u and p"]
  COR -->|mass imbalance high| MOM
  COR -->|continuity satisfied| DONE["Converged"]
```

```plot
{"title": "Mass imbalance falling over SIMPLE outer iterations", "xLabel": "outer iteration", "yLabel": "log10(continuity residual)", "xRange": [0, 12], "yRange": [-6, 0], "grid": true, "functions": [{"expr": "-0.45*x", "label": "continuity residual", "color": "#dc2626"}]}
```

```python
# Sketch of one SIMPLE outer loop (schematic, not a full solver)
def simple_iteration(u_star, p_star, alpha_p=0.3):
    p_corr = solve_pressure_correction(u_star)   # from continuity defect
    p_new  = p_star + alpha_p * p_corr
    u_new  = correct_velocity(u_star, p_corr)    # makes div(u) -> 0
    return u_new, p_new

def solve_pressure_correction(u):  return 0.0    # placeholder
def correct_velocity(u, p):        return u      # placeholder
print("SIMPLE: momentum -> p' -> correct -> repeat")
```

**Next:** modelling the chaos — turbulence and RANS.
