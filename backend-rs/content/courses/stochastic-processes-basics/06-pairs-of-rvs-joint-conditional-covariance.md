\
# Pairs of RVs: joint, conditional, covariance

Two RVs $X$ and $Y$ are described jointly by $f_{X,Y}(x,y)$. **Marginals** come
from integrating out the other variable, and the **conditional** density is

$$f_{Y\mid X}(y\mid x) = \frac{f_{X,Y}(x,y)}{f_X(x)}.$$

$X$ and $Y$ are **independent** iff $f_{X,Y}(x,y) = f_X(x)\,f_Y(y)$ — the joint
factors into the marginals.

The **covariance** measures how they move together:

$$\operatorname{Cov}(X,Y) = E\!\big[(X-\mu_X)(Y-\mu_Y)\big] = E[XY] - \mu_X\mu_Y.$$

The **correlation coefficient** normalises it to $[-1, 1]$:

$$\rho_{XY} = \frac{\operatorname{Cov}(X,Y)}{\sigma_X\,\sigma_Y}.$$

$\rho = +1$ means a perfect rising line, $\rho = -1$ a perfect falling line,
$\rho = 0$ means **uncorrelated** (no *linear* relationship — they may still be
dependent). A picture of perfect positive vs perfect negative correlation:

```plot
{"title": "Correlation: the line Y relates to X", "xLabel": "x", "yLabel": "y", "xRange": [-3, 3], "yRange": [-3, 3], "functions": [{"expr": "x", "label": "ρ = +1", "color": "#2563eb"}, {"expr": "-x", "label": "ρ = -1", "color": "#dc2626"}, {"expr": "0", "label": "ρ = 0 (no linear trend)", "color": "#16a34a"}]}
```

A vital fact for the rest of the course: **independent ⇒ uncorrelated**, but the
converse is false in general. It *is* true for **jointly Gaussian** variables,
which is why Gaussian processes are so tractable.

**Next:** what happens to a distribution when you pass it through a function.
