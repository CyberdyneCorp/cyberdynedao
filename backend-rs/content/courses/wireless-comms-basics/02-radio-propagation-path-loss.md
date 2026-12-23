# Radio propagation & path loss

A radio signal gets weaker as it spreads out. In **free space** the received
power falls with the **square of distance**:

$$P_r = P_t\, G_t G_r \left(\frac{\lambda}{4\pi d}\right)^2,$$

the **Friis equation**. Doubling the distance cuts power to a quarter (−6 dB).
In the real world — ground reflections, buildings, foliage — power falls even
faster, modelled as $P_r \propto d^{-n}$ with a **path-loss exponent** $n$:

- $n = 2$: free space / line of sight.
- $n \approx 3$–$4$: urban and indoor environments.

The plot below shows received power (relative, linear scale) versus distance for
a few exponents — the higher $n$, the steeper the cliff:

```plot
{"title": "Received power vs distance (relative)", "xLabel": "distance d", "yLabel": "relative received power", "xRange": [1, 10], "yRange": [0, 1.05], "functions": [{"expr": "1/x^2", "label": "n = 2 (free space)", "color": "#2563eb"}, {"expr": "1/x^3", "label": "n = 3 (urban)", "color": "#16a34a"}, {"expr": "1/x^4", "label": "n = 4 (dense urban)", "color": "#dc2626"}]}
```

Engineers work in **decibels** because the numbers span huge ranges: path loss
of 120 dB means the received power is $10^{12}$ times weaker than transmitted.
Adding gains and subtracting losses in dB turns multiplication into addition —
which is exactly the link budget we build two lessons from now.

**Next:** the idea that lets millions of users share the same spectrum.
