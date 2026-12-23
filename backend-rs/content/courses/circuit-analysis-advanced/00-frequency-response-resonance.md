\
# Frequency response & resonance

Sweep the driving frequency and a circuit's response — gain and phase — traces
out its **frequency response**. The dramatic case is **resonance**, where a series
RLC circuit's inductive and capacitive reactances cancel.

At the **resonant frequency**

$$\omega_0 = \frac{1}{\sqrt{LC}},$$

the reactances cancel ($\omega_0 L = 1/\omega_0 C$), the impedance is purely
resistive and *minimum*, and the current **peaks**. The sharpness of that peak is
the **quality factor**

$$Q = \frac{\omega_0 L}{R} = \frac{1}{R}\sqrt{\frac{L}{C}},$$

and the **bandwidth** (the width between the half-power points) is
$\text{BW} = \omega_0/Q$. High $Q$ = a tall, narrow peak (a selective filter);
low $Q$ = a broad, gentle one. The curve below peaks at $\omega_0 = 10$:

```plot
{"title": "Series-RLC resonance: response peaks at ω₀ = 10", "xLabel": "ω (rad/s)", "yLabel": "normalised current", "xRange": [2, 25], "yRange": [0, 1.2], "functions": [{"expr": "1/sqrt(1 + (4*(x/10 - 10/x))^2)", "label": "|I(ω)| (high Q, narrow)", "color": "#dc2626"}, {"expr": "1/sqrt(1 + (1*(x/10 - 10/x))^2)", "label": "|I(ω)| (low Q, broad)", "color": "#2563eb"}], "points": [{"x": 10, "y": 1, "label": "ω₀ resonance", "color": "#16a34a", "size": 6}]}
```

A **parallel** RLC resonator is the dual: impedance is *maximum* at $\omega_0$ and
current is minimum. Resonance is the basis of radio tuning, oscillators and
filters.

**Next:** a general tool for any input — the Laplace transform.
