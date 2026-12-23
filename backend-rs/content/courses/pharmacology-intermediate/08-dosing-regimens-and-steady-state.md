
# Dosing regimens and steady state

Single doses rarely suffice; therapy needs concentrations held inside the
therapeutic window over time. With **repeated dosing** (or a constant infusion)
drug accumulates until input balances elimination, reaching **steady state**
after about 4–5 half-lives — independent of the dose size. The average
steady-state concentration is:

$$C_{ss} = \frac{F \cdot Dose}{CL \cdot \tau}$$

where $F$ is **bioavailability** (the fraction of an oral dose reaching the
systemic circulation, reduced by incomplete absorption and **first-pass**
hepatic metabolism) and $\tau$ is the dosing interval. Two levers shape the
profile: the **maintenance dose / rate** sets the steady-state *level* (via
$CL$), while the **interval** sets the peak-to-trough *fluctuation*.

To skip the slow climb, a **loading dose** $= C_{target} \cdot V_d / F$ fills
the volume of distribution at once — used when a fast effect matters (e.g.
loading digoxin or an antibiotic). Approach to steady state follows
$1 - e^{-k_e t}$.

```plot
{"title": "Approach to steady state during repeated dosing", "xLabel": "time (half-lives)", "yLabel": "fraction of Css", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1-exp(-0.7*x)", "label": "accumulation to Css", "color": "#2563eb"}]}
```

**Next:** test your understanding of the intermediate methods.
