\
# Confidence intervals with numpy & scipy

A point estimate ($\bar x = 5.0$) needs a **margin of error**. A confidence
interval is $\bar x \pm z^* \cdot \mathrm{SE}$, where $\mathrm{SE} = s/\sqrt{n}$
and $z^*$ is the Normal critical value (1.96 for 95%).

**By hand with numpy + scipy:**

```python
import numpy as np
from scipy import stats

x = np.array([4.1, 5.2, 3.8, 6.0, 4.7, 5.5, 4.9, 6.3, 5.1, 4.4])
n = x.size
mean = x.mean()
se = x.std(ddof=1) / np.sqrt(n)          # standard error of the mean

z = stats.norm.ppf(0.975)                # 1.959... — the 95% z critical value
ci_z = (mean - z * se, mean + z * se)    # large-sample (Normal) interval
```

**For small samples**, use the **t-distribution** (heavier tails) with $n-1$
degrees of freedom — or let scipy build the whole interval:

```python
tcrit = stats.t.ppf(0.975, df=n - 1)             # t critical value
ci_t = (mean - tcrit * se, mean + tcrit * se)

# One-call equivalent:
ci = stats.t.interval(0.95, df=n - 1, loc=mean, scale=se)
print(mean, ci)                                   # estimate and its 95% CI
```

The interval edges are $\bar x \pm 1.96\,\mathrm{SE}$ — increase $n$ and watch
them close in around the mean:

```plot
{"title": "95% confidence interval narrows with sample size", "xLabel": "x̄", "yLabel": "density", "xRange": [3, 7], "yRange": [0, 4], "controls": [{"name": "n", "range": [4, 80], "value": 10, "step": 1, "label": "sample size n"}], "functions": [{"expr": "exp(-(x-5)^2/(2*1/n))/sqrt(2*pi*1/n)", "label": "sampling distribution of x̄", "color": "#2563eb"}], "points": [{"xExpr": "5 - 1.96/sqrt(n)", "y": 0, "label": "lower 95%", "color": "#dc2626", "size": 7}, {"xExpr": "5 + 1.96/sqrt(n)", "y": 0, "label": "upper 95%", "color": "#dc2626", "size": 7}]}
```

> **Interpretation.** A 95% CI means: if you repeated the experiment many times,
> about 95% of the intervals you build would contain the true mean. It is *not*
> "95% probability the true mean is in this particular interval".

**Next:** deciding whether an effect is real — hypothesis testing.
