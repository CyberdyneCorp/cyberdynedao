
# The compliance minimisation problem

Topology optimization for stiffness is posed as **minimum compliance**.
Compliance $c$ is the work done by the external loads — the inverse of global
stiffness — so minimising it maximises stiffness. With a finite-element
discretisation, the design variables are element densities
$x_e \in [0, 1]$ (0 = void, 1 = solid):

$$\min_{x}\; c(x) = U^\top K(x)\, U \quad \text{s.t.}\quad K(x)\,U = F,\;\; \frac{V(x)}{V_0} \le f,\;\; 0 < x_{\min} \le x_e \le 1$$

Here $K$ is the global stiffness matrix, $U$ the displacement vector, $F$ the
load, and $f$ the **volume fraction** (e.g. keep 30% of the box). The constraint
$KU = F$ is just static equilibrium solved by FEA at every iteration.

```mermaid
flowchart LR
  X["Densities x_e"] --> K["Assemble K(x)"]
  K --> SOLVE["Solve K*U = F (FEA)"]
  SOLVE --> C["Compliance c = U^T K U"]
  C --> SENS["Sensitivities dc/dx_e"]
  SENS --> UPD["Update densities"]
  UPD --> X
```

The compliance objective is **self-adjoint**, which makes the sensitivity cheap
to compute (next lesson). Lower compliance is plotted against iteration below — a
typical monotone-ish descent toward a converged layout.

```plot
{"title": "Compliance descent during optimization", "xLabel": "iteration", "yLabel": "compliance (norm.)", "xRange": [0, 40], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "0.1+0.9*exp(-0.25*x)", "label": "c(x) decreasing", "color": "#2563eb"}]}
```

**Next:** SIMP — how a 0/1 problem becomes differentiable.
