
# Eigenvalues and long-run population growth

When a projection matrix $\mathbf{A}$ acts on most vectors it both rotates and
rescales them. But some special directions are only *stretched*, not turned:
for an **eigenvector** $\mathbf{v}$, $\mathbf{A}\mathbf{v} = \lambda \mathbf{v}$,
where the scalar $\lambda$ is its **eigenvalue**. Eigenvalues capture the
intrinsic behaviour of a linear system independent of starting conditions.

For a Leslie matrix the **dominant eigenvalue** $\lambda_1$ (the largest in
magnitude) is the **asymptotic growth rate** per time step: $\lambda_1 > 1$
means long-run growth, $\lambda_1 < 1$ decline, $\lambda_1 = 1$ a stationary
population. Its eigenvector gives the **stable stage distribution** — the fixed
proportions of eggs, juveniles and adults the population settles into,
whatever its initial composition.

The same idea governs stability of equilibria in differential-equation models:
eigenvalues of the system's **Jacobian** at a steady state determine whether
small perturbations decay (stable) or grow (unstable).

```plot
{"title": "Long-run growth set by the dominant eigenvalue", "xLabel": "time step", "yLabel": "log total N", "xRange": [0, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "0.4*x", "label": "slope = ln(lambda1)", "color": "#dc2626"}]}
```

**Next:** probability and the randomness in biological data.
