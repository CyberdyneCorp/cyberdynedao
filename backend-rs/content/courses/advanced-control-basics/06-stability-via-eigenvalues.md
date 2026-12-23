# Stability via eigenvalues

Because the free response is built from modes $e^{\lambda_i t}$, the stability
of an LTI system is read **directly off the eigenvalues of $A$** (the roots of
$\det(sI - A) = 0$, which are also the poles):

- **Asymptotically stable** — every eigenvalue has **negative real part**
  ($\operatorname{Re}\lambda_i < 0$). All modes decay; the state returns to the
  origin.
- **Marginally stable** — simple eigenvalues on the imaginary axis
  ($\operatorname{Re}\lambda_i = 0$), none in the right half-plane: bounded,
  non-decaying oscillation.
- **Unstable** — any eigenvalue with **positive real part**: that mode grows
  without bound.

Complex pairs $\lambda = -\sigma \pm j\omega$ give a decaying oscillation
$e^{-\sigma t}\cos(\omega t)$: $\sigma$ sets the decay envelope, $\omega$ the
ringing frequency. Below, the same oscillation frequency with a stable envelope
($\sigma > 0$) versus an unstable one ($\sigma < 0$):

```plot
{"title": "Eigenvalue real part decides stability of a mode", "xLabel": "time t", "yLabel": "state x(t)", "xRange": [0, 8], "yRange": [-2.5, 2.5], "functions": [{"expr": "exp(-0.4*x)*cos(3*x)", "label": "stable: Re λ = -0.4", "color": "#2563eb"}, {"expr": "exp(0.25*x)*cos(3*x)", "label": "unstable: Re λ = +0.25", "color": "#dc2626"}]}
```

This is the central payoff of the state-space view: design becomes "move the
eigenvalues into the left half-plane and place them where you want" — the
**pole-placement** problem of the Intermediate course. But moving them requires
two structural properties first.

**Next:** can we even reach every state? Controllability.
