
# Logarithms: pH, log scales and linearising data

The **logarithm** is the inverse of the exponential: if $y = e^x$ then
$x = \ln y$. Logs turn multiplication into addition
($\log(ab) = \log a + \log b$) and powers into products
($\log(a^n) = n \log a$). This is exactly what we need when quantities span
many orders of magnitude.

Biology is full of log scales. **pH** is defined as
$\text{pH} = -\log_{10}[\text{H}^+]$, so a one-unit pH drop means a ten-fold
rise in hydrogen-ion concentration. Decibels, the Richter scale, and serial
dilutions are all logarithmic.

Logs also **linearise** exponential data. Take $N(t) = N_0 e^{r t}$ and apply
the natural log: $\ln N = \ln N_0 + r t$. Plotting $\ln N$ against $t$ gives a
straight line whose slope is the growth rate $r$ — the standard way to read a
growth rate off a bacterial growth curve, and far more robust than guessing
$r$ from the raw exponential.

```plot
{"title": "Semi-log: ln N is linear in time", "xLabel": "time (h)", "yLabel": "ln(N/N0)", "xRange": [0, 6], "yRange": [0, 2], "grid": true, "functions": [{"expr": "0.3*x", "label": "ln N = r t, slope = r", "color": "#dc2626"}]}
```

**Next:** the derivative — measuring instantaneous rates of change.
