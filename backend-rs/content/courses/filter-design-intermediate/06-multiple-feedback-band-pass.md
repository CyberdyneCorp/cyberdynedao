\
# Multiple-feedback band-pass

For a band-pass you want gain over a band centred on $\omega_0$ and attenuation
on both sides. The **multiple-feedback (MFB)** topology uses one inverting op-amp
with two feedback paths to realise

$$H(s) = \frac{-K\,(\omega_0/Q)\,s}{s^2 + \dfrac{\omega_0}{Q}\,s + \omega_0^2}.$$

The **bandwidth** is $\mathrm{BW} = \omega_0/Q$, so a high $Q$ means a narrow,
selective band. Slide $Q$ to trade selectivity against bandwidth:

```plot
{"title": "Band-pass: Q sets selectivity (BW = ω₀/Q)", "xLabel": "ω/ω₀", "yLabel": "|H| (normalised)", "xRange": [0, 3], "yRange": [0, 1.1], "controls": [{"name": "Q", "range": [1, 12], "value": 4, "label": "quality factor Q"}], "functions": [{"expr": "(x/Q)/sqrt((1-x^2)^2 + (x/Q)^2)", "label": "|H(jω)| band-pass", "color": "#2563eb"}], "points": [{"x": 1, "y": 1, "label": "centre ω₀", "color": "#dc2626", "size": 6}]}
```

The MFB band-pass stage — note the two feedback elements returning to the
virtual-ground node:

```mermaid
flowchart LR
    VIN([Vin]) --> R1[R1] --> N((node))
    N -. C1 .-> M((− / virtual gnd))
    N -. R2 .-> GND([ground])
    M --> OP[op-amp] --> VOUT([Vout])
    M -. C2 .-> VOUT
    M -. R3 .-> VOUT
    P((+)) --> GND
    P --> OP
```

MFB holds its Q better than Sallen-Key and inverts the signal; it is the default
choice for moderate-Q active band-pass filters.

**Next:** getting steeper by cascading.
