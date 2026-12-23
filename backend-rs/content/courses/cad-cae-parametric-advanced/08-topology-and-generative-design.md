
# Topology and generative design

**Topology optimization** computes the optimal material layout for a load path
rather than tuning a fixed shape. The classic **SIMP** (Solid Isotropic Material
with Penalization) method gives each element a density $\rho_e \in [0,1]$ and
minimizes compliance (maximizes stiffness) under a volume budget:

$$\min_{\rho}\; C(\rho)=\mathbf{U}^{\top}\mathbf{K}(\rho)\,\mathbf{U}
\quad \text{s.t.}\quad \frac{V(\rho)}{V_0}\le f,\;\; 0<\rho_{\min}\le\rho_e\le 1,$$

with stiffness penalized as $E_e = E_{\min} + \rho_e^{\,p}(E_0-E_{\min})$,
$p\approx 3$, pushing densities toward solid or void. **Generative design**
wraps this in a multi-objective, manufacturing-aware search that returns many
candidate geometries. Compliance falls over the optimization iterations:

```plot
{"title": "Topology optimization: compliance vs iteration", "xLabel": "iteration", "yLabel": "normalized compliance", "xRange": [0, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "compliance convergence", "color": "#16a34a"}]}
```

```matlab
% One SIMP optimality-criteria density update (core of 99-line topopt)
function xnew = oc_update(x, dc, volfrac, move)
    l1 = 0; l2 = 1e9;
    while (l2 - l1) / (l1 + l2 + 1e-9) > 1e-3
        lmid = 0.5 * (l1 + l2);
        xnew = max(1e-3, max(x - move, ...
               min(1.0, min(x + move, x .* sqrt(-dc / lmid)))));
        if mean(xnew(:)) > volfrac   % too much material -> raise multiplier
            l1 = lmid;
        else
            l2 = lmid;
        end
    end
end
```

```mermaid
flowchart LR
  SPEC["Loads + supports + volume target"] --> FE["FE solve -> compliance"]
  FE --> SENS["Sensitivity dC/drho"]
  SENS --> UPD["OC / MMA density update"]
  UPD --> FILT["Filter (mesh independence)"]
  FILT -->|"not converged"| FE
  FILT -->|"converged"| SMOOTH["Smooth -> manufacturable CAD"]
```

Outputs need **interpretation and smoothing** into manufacturable geometry, and
modern tools (Fusion 360 Generative Design, nTopology) add lattice infills and
AM/CNC constraints so candidates are buildable, not just optimal on paper.

**Next:** wiring everything into an automated pipeline and a digital twin.
