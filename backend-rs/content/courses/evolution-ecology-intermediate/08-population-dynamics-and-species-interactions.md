
# Population dynamics and species interactions

Populations change through births, deaths, immigration and emigration. With
unlimited resources growth is **exponential**, $\frac{dN}{dt} = rN$, giving
$N(t) = N_0 e^{rt}$ and a fixed doubling time $\ln 2 / r$. Real environments
impose a **carrying capacity** $K$, yielding the **logistic** model
$\frac{dN}{dt} = rN(1 - N/K)$ that decelerates as $N \to K$.

```mermaid
flowchart LR
  EXP["Exponential: dN/dt = rN"] --> LIM["Add resource limit"]
  LIM --> LOG["Logistic: dN/dt = rN(1 - N/K)"]
  LOG --> EQ["Equilibrium at N = K"]
```

Interactions couple populations. The **Lotka-Volterra** predator-prey equations
produce out-of-phase oscillations; **competition** models predict coexistence or
exclusion depending on competition coefficients. **Density dependence** is the
engine: per-capita growth declines as the population fills its niche. Plotting
per-capita growth rate $r(1 - N/K)$ against $N$ gives a straight line falling to
zero exactly at $K$ — the signature of logistic regulation.

```plot
{"title": "Per-capita growth rate versus population size (logistic)", "xLabel": "population N (units of K)", "yLabel": "per-capita growth rate", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-x", "label": "r(1 - N/K)", "color": "#dc2626"}]}
```

**Next:** consolidate the quantitative methods.
