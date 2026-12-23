# Noise & sensitivity: BER, Q-factor & the eye

A receiver decides "1 or 0" by comparing the signal to a threshold. Noise
(thermal noise, **shot noise**, amplifier and APD excess noise) blurs the 1 and 0
levels; when they overlap enough, the decision flips and we get a **bit error**.
Link quality is the **bit error ratio (BER)**, with $10^{-9}$ to $10^{-12}$ typical
before forward error correction.

A clean summary is the **Q-factor** — the separation of the 1 and 0 levels
measured in noise units:

$$Q = \frac{\mu_1 - \mu_0}{\sigma_1 + \sigma_0}, \qquad \text{BER} \approx \tfrac12\,\mathrm{erfc}\!\left(\tfrac{Q}{\sqrt2}\right).$$

A bigger $Q$ means an exponentially smaller BER: $Q = 6$ gives BER $\approx 10^{-9}$,
$Q = 7$ gives $\approx 10^{-12}$. BER falls off a cliff as $Q$ rises:

```plot
{"title": "BER plunges as the Q-factor rises (log-like decay)", "xLabel": "Q-factor", "yLabel": "−log₁₀(BER)", "xRange": [3, 8], "yRange": [0, 14], "functions": [{"expr": "0.22*x*x - 0.1", "label": "≈ −log₁₀ BER", "color": "#2563eb"}], "points": [{"x": 6, "y": 9, "label": "Q = 6 → BER 1e−9", "color": "#dc2626", "size": 6}, {"x": 7, "y": 12, "label": "Q = 7 → BER 1e−12", "color": "#16a34a", "size": 6}]}
```

Engineers *see* $Q$ in the **eye diagram** — overlay many bit periods and the
1s/0s trace an open "eye". A tall, wide eye = healthy margin; noise closes it
vertically, jitter and dispersion close it horizontally. Below is the upper rail
of an eye opening and re-closing across a bit period:

```plot
{"title": "Eye diagram envelope: opening over one bit period", "xLabel": "time within bit (UI)", "yLabel": "amplitude", "xRange": [0, 1], "yRange": [0, 1.1], "functions": [{"expr": "0.5 + 0.45*sin(pi*x)", "label": "upper rail (1-level)", "color": "#2563eb"}, {"expr": "0.5 - 0.45*sin(pi*x)", "label": "lower rail (0-level)", "color": "#dc2626"}], "points": [{"x": 0.5, "y": 0.95, "label": "best sampling instant (eye widest)", "color": "#16a34a", "size": 6}]}
```

**Sensitivity** is the smallest received power that still meets the target BER.
The gap between received power and sensitivity is the same link margin from the
power budget — now expressed as confidence in the bits.

**Next:** the real-world losses at every joint.
