
# The dose-response curve

Plot drug effect against concentration and you get a hyperbola; plot it against
the **logarithm** of concentration and it becomes a familiar **sigmoid**. The
log axis spreads out the wide concentration range and makes the linear middle
region — the most informative part — easy to read and compare.

The graded relationship is captured by the **Hill-Langmuir equation**:

$$E = \frac{E_{max} \cdot [D]^n}{EC_{50}^n + [D]^n}$$

Here $E_{max}$ is the maximal effect, $EC_{50}$ is the concentration producing
half-maximal effect, and $n$ is the **Hill coefficient**, which reflects
cooperativity and steepens the curve when $n > 1$. Reading the curve: its
**ceiling** reports efficacy, its **horizontal position** reports potency.

A **quantal** dose-response, by contrast, plots the *fraction of a population*
showing an all-or-nothing response, yielding the median effective dose
$ED_{50}$ used in safety calculations.

```plot
{"title": "Sigmoidal log dose-response curve", "xLabel": "log dose", "yLabel": "effect (fraction of Emax)", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "graded response", "color": "#2563eb"}]}
```

**Next:** potency, efficacy and the therapeutic window.
