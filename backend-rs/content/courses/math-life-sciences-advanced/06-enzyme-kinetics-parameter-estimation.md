
# Enzyme kinetics: parameter estimation

Turning the Michaelis-Menten model into numbers means estimating $V_{max}$ and
$K_m$ from initial-velocity data $\{[S]_i, v_i\}$. Historically this was done by
**linearisation** — Lineweaver-Burk ($1/v$ vs $1/[S]$), Eadie-Hofstee, or
Hanes-Woolf plots. These are pedagogically neat but statistically biased: the
reciprocal transform inflates the influence of low-substrate points where noise
is largest, distorting the estimates.

The accepted modern method is **nonlinear least squares**: fit
$v = \frac{V_{max}[S]}{K_m + [S]}$ directly by minimising
$\sum_i (v_i - \hat v_i)^2$, using an optimiser such as Levenberg-Marquardt
(`scipy.optimize.curve_fit`) with sensible initial guesses. This yields unbiased
estimates and proper standard errors. For cooperative enzymes, fit the Hill
equation and report the Hill coefficient. **Weighted** fitting accounts for
heteroscedastic noise, and a **global fit** across inhibitor concentrations can
distinguish competitive from non-competitive inhibition by sharing parameters.

```plot
{"title": "Michaelis-Menten fit to initial-velocity data", "xLabel": "[S] (uM)", "yLabel": "v (uM/s)", "xRange": [0, 30], "yRange": [0, 8], "grid": true, "functions": [{"expr": "8*x/(4+x)", "label": "fitted v = Vmax[S]/(Km+[S]), Km=4", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  Assay[Initial-rate assay] --> Pts[v vs S data]
  Pts --> NLS[Nonlinear least squares]
  NLS --> Est[Vmax, Km plus standard errors]
```

**Next:** multi-compartment pharmacokinetics.
