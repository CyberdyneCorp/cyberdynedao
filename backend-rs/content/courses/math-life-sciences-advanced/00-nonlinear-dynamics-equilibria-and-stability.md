
# Nonlinear dynamics, equilibria and stability

Most real biological systems are **nonlinear**, and their interesting behaviour
lives at and around **equilibria** (steady states) where all rates vanish,
$\frac{dx}{dt} = 0$. The central question is **stability**: if the system is
nudged, does it return to equilibrium or run away?

For a one-variable system $\frac{dx}{dt} = f(x)$, linearise near an equilibrium
$x^*$: stability is decided by the sign of $f'(x^*)$. If $f'(x^*) < 0$ the
perturbation decays (stable); if $f'(x^*) > 0$ it grows (unstable). For systems
of several variables, compute the **Jacobian matrix** of partial derivatives and
examine its **eigenvalues** — all with negative real part means a stable
equilibrium. As a parameter changes, equilibria can appear, vanish or swap
stability: a **bifurcation**, the mathematical signature of a biological switch
or tipping point.

```plot
{"title": "Phase line: dx/dt vs x (stable root where slope < 0)", "xLabel": "x", "yLabel": "dx/dt = r x (1 - x/K)", "xRange": [0, 12], "yRange": [-3, 3], "grid": true, "functions": [{"expr": "0.5*x*(1 - x/10)", "label": "logistic rate; x*=10 stable, x*=0 unstable", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  P[Perturbation] --> J[Linearise: Jacobian at x*]
  J --> E{Re of all eigenvalues < 0?}
  E -->|yes| S[Stable: returns]
  E -->|no| U[Unstable: diverges]
```

**Next:** predator-prey and competition dynamics.
