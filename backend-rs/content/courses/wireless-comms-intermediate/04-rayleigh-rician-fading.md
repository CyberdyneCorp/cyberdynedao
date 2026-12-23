# Rayleigh & Rician fading

When many multipath components add up with random phases, the envelope of the
received signal becomes a **random variable** with a characteristic distribution.

- **Rayleigh fading** — *no* dominant path (e.g. a non-line-of-sight city
  street). The envelope $r$ follows the **Rayleigh distribution**

  $$p(r) = \frac{r}{\sigma^2}\,e^{-r^2/(2\sigma^2)},\qquad r \ge 0.$$

  Deep fades are common, which is brutal for reliability.
- **Rician fading** — a *strong* line-of-sight path plus scatter. Parametrised by
  the **K-factor** (ratio of LOS power to scattered power); large $K$ → fades are
  shallow and the link behaves almost like free space, small $K$ → it degrades
  toward Rayleigh.

The plot shows the Rayleigh envelope density — note the long tail of low values
(the dangerous deep fades):

```plot
{"title": "Rayleigh fading envelope density", "xLabel": "envelope r", "yLabel": "probability density", "xRange": [0, 5], "yRange": [0, 0.7], "functions": [{"expr": "x*exp(-x^2/2)", "label": "Rayleigh (σ = 1)", "color": "#2563eb"}, {"expr": "(x/2.25)*exp(-x^2/4.5)", "label": "Rayleigh (σ = 1.5)", "color": "#16a34a"}]}
```

These models tell us how *often* the link is in a fade, which drives the **fade
margin** in the link budget and the case for diversity. Mobility also adds the
**Doppler shift** $f_d = \frac{v}{\lambda}$, which sets how *fast* the fading
changes.

**Next:** how we actually put bits on the carrier.
