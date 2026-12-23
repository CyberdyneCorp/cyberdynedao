
# Steady states and stability analysis

A **steady state (fixed point)** is where every derivative is zero — the system
holds constant. Setting $\frac{dx}{dt}=0$ and solving gives the fixed points,
but we also need their **stability**: do small perturbations decay (stable) or
grow (unstable)?

We linearise around the fixed point and compute the **Jacobian** matrix of
partial derivatives. The signs of its **eigenvalues** decide stability: if all
eigenvalues have negative real part the state is stable; a positive real part
makes it unstable. Complex eigenvalues signal oscillatory approach. This is the
same local-linearisation logic used throughout dynamical systems.

```mermaid
flowchart LR
  ODE["dx/dt = f(x)"] --> FP["Solve f(x*)=0"]
  FP --> JAC["Jacobian J at x*"]
  JAC --> EIG["Eigenvalues of J"]
  EIG --> STAB["Stable / unstable"]
```

Near a stable fixed point a perturbation decays exponentially; near an unstable
one it grows — the two qualitatively different fates:

```plot
{"title": "Perturbation fate near a fixed point", "xLabel": "time", "yLabel": "perturbation size", "xRange": [0, 6], "yRange": [0, 6], "grid": true, "functions": [{"expr": "exp(-0.7*x)", "label": "stable (decays)", "color": "#16a34a"}, {"expr": "exp(0.5*x)", "label": "unstable (grows)", "color": "#dc2626"}]}
```

**Next:** when feedback makes the system oscillate or switch.
