# Power-quality fundamentals: sags, swells & interruptions

Ideal mains is a clean sinusoid at constant amplitude and frequency. **Power
quality** measures how far reality departs from that ideal. The most common
disturbances are *voltage variations*:

- **Sag (dip)** — a short drop to 10–90% of nominal (e.g. a large motor starting,
  or a fault elsewhere). Most common and most disruptive.
- **Swell** — a short rise above 110% (e.g. a big load switching off, or a fault
  on another phase).
- **Interruption** — voltage falls below 10% (effectively off) for a moment to
  minutes.

Magnitude and **duration** together classify each event (the IEC / IEEE 1159
view). Below, the blue curve is a healthy waveform and the red curve a sag —
notice the reduced amplitude over part of the cycle:

```plot
{"title": "Voltage sag: reduced amplitude vs the healthy waveform", "xLabel": "time (rad)", "yLabel": "voltage (pu)", "xRange": [0, 12.6], "yRange": [-1.3, 1.3], "grid": true, "functions": [{"expr": "sin(x)", "label": "nominal (1.0 pu)", "color": "#2563eb"}, {"expr": "0.6*sin(x)", "label": "sag (0.6 pu)", "color": "#dc2626"}]}
```

Sensitive equipment (drives, servers, PLCs) trips on even brief sags, so power
quality is a money problem, not just a tidiness one.

**Next:** a subtler distortion — harmonics.
