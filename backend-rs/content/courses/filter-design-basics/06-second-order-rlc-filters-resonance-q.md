\
# Second-order RLC filters: resonance & Q

Put R, L and C together and you get a **second-order** filter that can be sharp —
and can **resonate**. Its low-pass transfer function is

$$H(s) = \frac{\omega_0^2}{s^2 + \dfrac{\omega_0}{Q}\,s + \omega_0^2},$$

with **natural frequency** $\omega_0 = 1/\sqrt{LC}$ and **quality factor** $Q$
setting how peaked the response is. High $Q$ → a tall resonant bump near
$\omega_0$ and a fast $-40\,$dB/decade roll-off; low $Q$ → a smooth, well-damped
curve. Slide $Q$ and watch the peak grow:

```plot
{"title": "Second-order low-pass: Q controls the resonant peak", "xLabel": "ω/ω₀", "yLabel": "|H|", "xRange": [0, 3], "yRange": [0, 4], "controls": [{"name": "Q", "range": [0.4, 8], "value": 2, "label": "quality factor Q"}], "functions": [{"expr": "1/sqrt((1-x^2)^2 + (x/Q)^2)", "label": "|H(jω)|", "color": "#2563eb"}], "points": [{"x": 1, "y": 0, "label": "ω₀", "color": "#dc2626", "size": 6}]}
```

- $Q = 0.707$ (**maximally flat**, Butterworth) — no peak, the flattest passband.
- $Q < 0.5$ — overdamped, two real poles.
- $Q$ large — a sharp, narrow band-pass when tapped across the resistor.

The series RLC topology:

```mermaid
flowchart LR
    VIN([Vin]) --> L[L]
    L --> R[R]
    R --> N((node))
    N --> VOUT([Vout])
    N --> C[C]
    C --> GND([ground])
```

Resonance is power: it makes band-pass and notch filters possible, but a high-Q
circuit also rings and is sensitive to component values.

**Next:** how a spec sheet describes all of this.
