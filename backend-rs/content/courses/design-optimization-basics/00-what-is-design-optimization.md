
# What is design optimization

**Design optimization** is the systematic search for the design that is *best*
according to a measurable criterion, while respecting every requirement. Instead
of accepting the first feasible design, we let mathematics push the design toward
the boundary of what is achievable: lightest bracket that does not yield, cheapest
gearbox that meets the life target, most efficient wing that fits the envelope.

Every optimization problem has three ingredients: an **objective** (what we
minimize or maximize), **design variables** (what we are free to change) and
**constraints** (what must hold). Choosing them well is most of the work — a
sloppy formulation optimizes the wrong thing perfectly.

```mermaid
flowchart LR
  N["Design need"] --> V["Choose design variables x"]
  V --> O["Define objective f(x)"]
  O --> C["List constraints g, h"]
  C --> S["Solve the program"]
  S --> E["Interpret & verify"]
  E -->|"refine"| V
```

A toy example: minimize the mass of a solid round rod that must carry a tensile
load without yielding. The mass grows with cross-section area, while the stress
constraint sets a *minimum* area — the optimum sits exactly where the constraint
becomes active. Most engineering optima live on a constraint, not in the interior.

```plot
{"title": "Rod mass vs diameter (objective to minimize)", "xLabel": "diameter d (mm)", "yLabel": "mass m (kg)", "xRange": [0, 40], "yRange": [0, 12], "grid": true, "functions": [{"expr": "0.0061*x^2", "label": "m ~ d^2", "color": "#2563eb"}]}
```

**Next:** writing this down as a standard optimization problem.
