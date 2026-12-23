
# Linear regression and curve fitting

To extract parameters from data we **fit a model**. **Linear regression** finds
the line $y = a x + b$ that best predicts $y$ from $x$ by minimising the sum of
squared residuals, $\sum_i (y_i - (a x_i + b))^2$ — the **least-squares**
criterion. The slope $a$ estimates how much $y$ changes per unit $x$; the
coefficient of determination $R^2$ reports the fraction of variance explained.

Many biological relationships are **nonlinear** (Michaelis-Menten, sigmoid
dose-response, exponential growth). Two routes exist. You can **linearise** —
e.g. the Lineweaver-Burk double-reciprocal plot turns Michaelis-Menten into a
straight line $1/v$ vs $1/[S]$ — but this distorts the error structure and is
now discouraged. The modern approach is **nonlinear least squares**, fitting the
curve directly (e.g. `scipy.optimize.curve_fit`) to estimate $V_{max}$ and
$K_m$ with proper confidence intervals.

```plot
{"title": "Least-squares line through noisy data", "xLabel": "x", "yLabel": "y", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "1.1*x + 0.5", "label": "best-fit line (minimises sum of squares)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  D[Data points] --> M[Model y = f(x; params)]
  M --> L[Loss = sum of squared residuals]
  L --> O[Optimise params to minimise loss]
  O --> F[Fitted parameters + CIs]
```

**Next:** differential equations and rates that drive change.
