\
# Impedance & admittance

In the phasor domain, every element obeys a generalised Ohm's law
$\mathbf{V} = \mathbf{Z}\,\mathbf{I}$, where $\mathbf{Z}$ is the complex
**impedance** (ohms). Its reciprocal is the **admittance** $\mathbf{Y} = 1/\mathbf{Z}$.

The three elements:

$$\mathbf{Z}_R = R, \qquad \mathbf{Z}_L = j\omega L, \qquad
\mathbf{Z}_C = \frac{1}{j\omega C} = -\frac{j}{\omega C}.$$

Writing $\mathbf{Z} = R + jX$, the **reactance** $X$ is positive for inductors
(voltage *leads* current) and negative for capacitors (voltage *lags*). Crucially,
**series and parallel combine exactly as for resistors** — series impedances add,
parallel admittances add — so all your DC tricks (dividers, nodal, mesh,
Thevenin) carry straight over, now with complex numbers.

Reactance is frequency-dependent. An inductor's magnitude $|Z_L| = \omega L$ rises
with frequency (blocks high frequencies); a capacitor's $|Z_C| = 1/(\omega C)$
falls (passes high frequencies). They cross at the resonant frequency:

```plot
{"title": "Reactance magnitude vs frequency (L = 0.1 H, C = 0.1 F)", "xLabel": "ω (rad/s)", "yLabel": "|reactance| (Ω)", "xRange": [0.5, 20], "yRange": [0, 12], "functions": [{"expr": "0.1*x", "label": "|Z_L| = ωL (rises)", "color": "#dc2626"}, {"expr": "1/(0.1*x)", "label": "|Z_C| = 1/(ωC) (falls)", "color": "#2563eb"}], "points": [{"x": 10, "y": 1, "label": "ω₀ = 1/√(LC)", "color": "#16a34a", "size": 6}]}
```

**Next:** what all this means for power delivered by an AC source.
