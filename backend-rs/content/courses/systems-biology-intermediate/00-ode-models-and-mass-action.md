
# ODE models and mass action

The workhorse of dynamical systems biology is a system of **ordinary
differential equations (ODEs)**: each species' concentration changes at a rate
set by the reactions that make and consume it. The **law of mass action** says a
reaction's rate is proportional to the product of reactant concentrations. For
$A + B \rightarrow C$ with rate constant $k$, the production of C is
$$\frac{d[C]}{dt} = k\,[A][B]$$
and A and B are consumed at the same rate.

For enzymatic and regulatory steps we substitute Michaelis–Menten or Hill
terms. Stacking these balance equations for every species gives a model we
integrate numerically (e.g. with SciPy `odeint`/`solve_ivp`, COPASI, or
Tellurium) to predict time courses.

```mermaid
flowchart LR
  A["A"] --> RXN["k: A + B -> C"]
  B["B"] --> RXN
  RXN --> C["C"]
```

A simple first-order decay $\frac{d[A]}{dt} = -k[A]$ has the closed-form
solution $[A](t) = [A]_0 e^{-kt}$:

```plot
{"title": "First-order decay [A](t) = A0 * exp(-kt), k=0.5", "xLabel": "time", "yLabel": "[A]", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "[A](t)", "color": "#2563eb"}]}
```

**Next:** finding and judging steady states.
