\
# Sallen-Key second-order LP & HP

The **Sallen-Key** stage is the workhorse second-order active filter: one op-amp
(usually as a unity-gain buffer), two resistors and two capacitors. Its low-pass
transfer function has the standard form

$$H(s) = \frac{K\,\omega_0^2}{s^2 + \dfrac{\omega_0}{Q}\,s + \omega_0^2},$$

where the RC values set $\omega_0$ and the **Q is chosen by the component
ratios** — no inductor needed. Picking $Q = 0.707$ gives the maximally flat
(Butterworth) response; higher Q sharpens the knee at the cost of a peak:

```plot
{"title": "Sallen-Key low-pass: choose Q via component ratios", "xLabel": "ω/ω₀", "yLabel": "|H|", "xRange": [0, 3], "yRange": [0, 3], "controls": [{"name": "Q", "range": [0.5, 6], "value": 0.707, "label": "design Q"}], "functions": [{"expr": "1/sqrt((1-x^2)^2 + (x/Q)^2)", "label": "|H(jω)|", "color": "#2563eb"}], "points": [{"x": 1, "y": 0, "label": "ω₀", "color": "#dc2626", "size": 6}]}
```

Swap the positions of the resistors and capacitors and the **same topology
becomes a high-pass** — a clean mirror image:

```plot
{"title": "Sallen-Key high-pass (Q = 0.707)", "xLabel": "ω/ω₀", "yLabel": "|H|", "xRange": [0, 4], "yRange": [0, 1.2], "functions": [{"expr": "x^2/sqrt((1-x^2)^2 + (x*1.414)^2)", "label": "|H(jω)| high-pass", "color": "#16a34a"}], "points": [{"x": 1, "y": 0.707, "label": "ω₀ (−3 dB)", "color": "#dc2626", "size": 6}]}
```

The Sallen-Key low-pass network:

```mermaid
flowchart LR
    VIN([Vin]) --> R1[R1] --> A((node A))
    A --> R2[R2] --> P((+ op-amp))
    P --> OP[op-amp buffer] --> VOUT([Vout])
    P -. C2 .-> GND([ground])
    A -. C1 .-> VOUT
    OP --> M((−))
    M --> VOUT
```

Sallen-Key is popular because it is simple and low-Q-friendly; at very high Q it
becomes sensitive, which the multiple-feedback topology handles better.

**Next:** an active band-pass.
