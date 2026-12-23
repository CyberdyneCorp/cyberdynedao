\
# Hypothesis testing with scipy.stats

A **hypothesis test** asks whether the data is surprising under a default
assumption $H_0$. We compute a **test statistic** and its **p-value** — the
probability of a result at least this extreme if $H_0$ were true. Small p-value
($< \alpha$, typically 0.05) → reject $H_0$.

**One-sample t-test** — is the mean different from a target $\mu_0$?

```python
import numpy as np
from scipy import stats

rng = np.random.default_rng(0)
x = rng.normal(loc=5.3, scale=1.0, size=40)

t_stat, p = stats.ttest_1samp(x, popmean=5.0)   # H0: mean == 5.0
print(t_stat, p)                                 # reject H0 if p < 0.05
```

**Two-sample t-test** — do two groups have different means?

```python
a = rng.normal(50, 8, size=120)
b = rng.normal(54, 8, size=120)

# Welch's t-test does not assume equal variances (the safer default):
t_stat, p = stats.ttest_ind(a, b, equal_var=False)
print(p)                                          # p < 0.05 → means differ
```

**Chi-square test** — are two categorical variables independent?

```python
# Contingency table: rows = group, columns = outcome (clicked / not)
table = np.array([[30, 70],
                  [45, 55]])
chi2, p, dof, expected = stats.chi2_contingency(table)
print(chi2, p)                                    # p < 0.05 → not independent
```

Under $H_0$ the statistic follows a known null distribution; the p-value is the
tail area beyond the observed value. Slide the observed statistic into the tail
and watch the p-value shrink:

```plot
{"title": "Null distribution; the p-value is the tail beyond the statistic", "xLabel": "test statistic", "yLabel": "density", "xRange": [-4, 4], "yRange": [0, 0.45], "controls": [{"name": "z0", "range": [0, 3.5], "value": 1, "label": "observed statistic"}], "functions": [{"expr": "exp(-x^2/2)/sqrt(2*pi)", "label": "H₀ distribution", "color": "#2563eb"}], "points": [{"xExpr": "z0", "yExpr": "exp(-z0^2/2)/sqrt(2*pi)", "label": "observed", "color": "#dc2626", "size": 7}, {"x": 1.96, "y": 0, "label": "5% cutoff", "color": "#16a34a", "size": 6}]}
```

Pick the test from the data type:

```mermaid
flowchart TD
    Q{What are you comparing?} -->|One mean vs a target| T1[ttest_1samp]
    Q -->|Two group means| T2[ttest_ind]
    Q -->|Paired before/after| TP[ttest_rel]
    Q -->|Counts in categories| CHI[chi2_contingency]
```

> ⚠️ A p-value is **not** the probability $H_0$ is true, and "not significant"
> is not "no effect". Beware p-hacking and multiple comparisons.

**Next:** measuring how two variables move together.
