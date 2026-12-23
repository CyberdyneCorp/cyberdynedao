# Endpoints, hypothesis testing and statistical power

Every trial defines a **primary endpoint** — the single outcome on which success
is judged (e.g. survival, blood pressure, a responder rate). Choosing it well,
and pre-specifying it, is decisive. **Surrogate endpoints** (a biomarker like
LDL cholesterol) speed trials but must reliably predict the clinical outcome.

Analysis frames a **null hypothesis** ($H_0$: no difference) against an
**alternative**. The **p-value** is the probability of data this extreme if
$H_0$ were true; rejecting $H_0$ risks a **Type I error** (false positive, rate
$\alpha$, conventionally 0.05). Missing a real effect is a **Type II error**
(rate $\beta$); **power** $= 1-\beta$ is the chance of detecting a true effect,
usually targeted at 0.80–0.90.

Required sample size grows as the effect you want to detect shrinks — roughly
$n \propto 1/\Delta^2$ for a difference $\Delta$ — so detecting small effects
needs many patients.

```plot
{"title": "Sample size vs effect size", "xLabel": "effect size", "yLabel": "relative sample size", "xRange": [0.2,3], "yRange": [0,30], "grid": true, "functions": [{"expr": "1/(x*x)", "label": "n proportional to 1/effect^2", "color": "#dc2626"}]}
```

Analysis follows the **intention-to-treat** principle (analyze patients as
randomized) to preserve randomization's protection, and **multiplicity**
corrections guard against false positives when many endpoints are tested.

**Next:** analyzing time-to-event data.
