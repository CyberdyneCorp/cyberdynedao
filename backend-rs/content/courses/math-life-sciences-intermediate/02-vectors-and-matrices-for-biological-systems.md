
# Vectors and matrices for biological systems

A **vector** holds several numbers at once — for example the abundances of three
life stages, $\mathbf{n} = (n_{\text{egg}}, n_{\text{juv}}, n_{\text{adult}})$.
A **matrix** is a rectangular table of numbers that *transforms* one vector into
another. Matrix-vector multiplication applies a rule to every component at once.

In demography, the **Leslie / Lefkovitch matrix** $\mathbf{A}$ projects a
stage-structured population one time step forward: $\mathbf{n}_{t+1} =
\mathbf{A}\,\mathbf{n}_t$. The matrix entries encode survival probabilities
(sub-diagonal) and fecundities (top row). Iterating the projection forecasts
the population trajectory and its eventual stage distribution.

Matrices also describe **compartment models**: rates of flow between
compartments (blood, tissue, gut) become entries of a transition matrix that
drives a system of differential equations. Solving such systems and analysing
their long-term behaviour is the bread and butter of pharmacokinetics and
systems biology.

```mermaid
flowchart LR
  Egg -->|survival s1| Juv
  Juv -->|survival s2| Adult
  Adult -->|fecundity f| Egg
```

```plot
{"title": "Projected total population size over time", "xLabel": "generation", "yLabel": "total N", "xRange": [0, 10], "yRange": [0, 100], "grid": true, "functions": [{"expr": "10*exp(0.2*x)", "label": "growth set by dominant eigenvalue", "color": "#16a34a"}]}
```

**Next:** eigenvalues and the long-run growth rate.
