
# Goals, constraints and the design space

A generative problem is an **optimization problem** in disguise. Three
ingredients define it: **design variables** (what the algorithm may change),
**objectives** (what to minimize or maximize) and **constraints** (what must hold
no matter what). Formally,

$$\min_{\mathbf{x}\in\mathcal{D}}\; f(\mathbf{x})
\quad \text{s.t.}\quad g_j(\mathbf{x}) \le 0, \;\; h_k(\mathbf{x}) = 0.$$

Here $\mathbf{x}$ might be the material distribution in a volume; $f$ the mass or
compliance; $g_j$ the stress limit, displacement limit or manufacturing rule. The
set of all feasible $\mathbf{x}$ is the **design space** $\mathcal{D}$ — usually
enormous, which is why a search is needed.

The two regions that matter are the **preserve / keep regions** (bolt bosses,
bearing seats, mating faces you must not touch) and the **obstacle / keep-out
regions** (where material is forbidden — clearance for a cable, a moving arm).
Everything between is the design region the algorithm fills.

```mermaid
flowchart TB
  PROB["Generative problem"] --> DV["Design variables - material in design region"]
  PROB --> OBJ["Objectives - min mass / max stiffness"]
  PROB --> CON["Constraints - stress, displacement, keep-out"]
  DV --> SEARCH["Search the design space D"]
  OBJ --> SEARCH
  CON --> SEARCH
  SEARCH --> FEAS["Feasible candidate designs"]
```

Adding a constraint shrinks the feasible region: the more you demand, the smaller
the fraction of the design space that qualifies, so a well-posed problem balances
ambition against feasibility.

```plot
{"title": "Fraction of design space remaining feasible vs constraints", "xLabel": "number of active constraints", "yLabel": "feasible fraction", "xRange": [0, 8], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "feasible fraction shrinks", "color": "#2563eb"}]}
```

**Next:** how generative design relates to topology optimization.
