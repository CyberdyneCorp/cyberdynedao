# Decibels, dBm & link-budget intuition

RF spans enormous ranges — a transmitter at $1\,\text{W}$, a received signal at
$10^{-12}\,\text{W}$. We compress that with **decibels** (logarithmic ratios) so
gains and losses simply **add**.

- **Power ratio in dB:** $\;G_{\text{dB}} = 10\log_{10}\dfrac{P_{\text{out}}}{P_{\text{in}}}$.
- **dBm** is power referenced to $1\,\text{mW}$: $\;P_{\text{dBm}} = 10\log_{10}\dfrac{P}{1\,\text{mW}}$.

Handy anchors: $0\,\text{dBm} = 1\,\text{mW}$, $+30\,\text{dBm} = 1\,\text{W}$,
$-30\,\text{dBm} = 1\,\mu\text{W}$. And $+3\,\text{dB} \approx \times 2$,
$+10\,\text{dB} = \times 10$.

The magic of dB: a chain's output level is just **input plus the gains minus the
losses**, each in dB. That is a **link budget**:

$$P_{\text{rx}} = P_{\text{tx}} + G_{\text{tx}} - L_{\text{path}} + G_{\text{rx}}.$$

The plot maps linear power ratio to dB — note how the curve flattens: huge linear
swings become small, addable dB steps.

```plot
{"title": "Power ratio → decibels: 10·log₁₀(ratio)", "xLabel": "power ratio (out/in)", "yLabel": "gain (dB)", "xRange": [0.1, 100], "yRange": [-12, 22], "functions": [{"expr": "10*log(x)/log(10)", "label": "10·log₁₀(ratio)", "color": "#2563eb"}], "points": [{"x": 2, "y": 3.01, "label": "×2 ≈ +3 dB", "color": "#dc2626", "size": 7}, {"x": 10, "y": 10, "label": "×10 = +10 dB", "color": "#16a34a", "size": 6}]}
```

A link budget tells you, before building anything, whether the receiver will even
hear the signal — the spec that drives every block's gain and noise target.

**Next:** matching impedances so that power actually transfers.
