# PK/PD modeling: linking exposure to effect

PK tells us the **concentration** over time; **pharmacodynamics (PD)** tells us
the **effect** at a given concentration. **PK/PD modeling** joins them so we can
predict effect over time and choose a dose rationally.

The workhorse PD relationship is the **Emax model**, a saturable
concentration-effect curve:

$$E = E_0 + \frac{E_{max}\,C}{EC_{50} + C}$$

Effect rises with concentration $C$, saturates at $E_{max}$, and reaches half
that at $EC_{50}$. Its hyperbolic (or, on a log scale, sigmoid) shape is why
doubling a dose rarely doubles effect once you are near the plateau.

```plot
{"title": "Emax concentration-effect", "xLabel": "concentration", "yLabel": "effect", "xRange": [0,20], "yRange": [0,10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "Emax model", "color": "#16a34a"}]}
```

Real drugs add wrinkles: a **Hill coefficient** steepens the curve when binding
is cooperative, and an **effect compartment** captures **hysteresis** — the lag
when effect trails plasma concentration. Population PK/PD methods (e.g.
**nonlinear mixed-effects modeling**, NONMEM) estimate typical parameters *and*
between-patient variability, supporting **model-informed drug development** and
dose individualization.

**Next:** the architecture of a controlled trial.
