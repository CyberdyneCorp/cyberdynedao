# Impulse voltage waveforms

Lightning and switching surges are reproduced in the lab as **standard impulse
waveforms** — a fast rise to a peak followed by a slow decay to zero. Each is
modelled as a **double-exponential**:

$$v(t) = V_0\,\big(e^{-\alpha t} - e^{-\beta t}\big),$$

where the fast term ($\beta$) sets the **front** (rise) and the slow term
($\alpha$) sets the **tail** (decay). Two standards dominate:

- **Lightning impulse** $1.2/50\,\mu s$ — a $1.2\,\mu s$ front to peak, decaying
  to half-value at $50\,\mu s$. It tests withstand against direct/induced
  lightning surges.
- **Switching impulse** $250/2500\,\mu s$ — a much slower front, used for EHV
  where switching surges, not lightning, set the design.

The double-exponential shape — sharp rise, long tail — looks like this:

```plot
{"title": "Standard impulse waveform: double-exponential (front + tail)", "xLabel": "time (relative µs)", "yLabel": "voltage (relative)", "xRange": [0, 10], "yRange": [0, 1.1], "functions": [{"expr": "1.03*(exp(-0.15*x) - exp(-2.5*x))", "label": "v(t) = V₀(e^(−αt) − e^(−βt))", "color": "#2563eb"}], "points": [{"x": 0.7, "y": 0.78, "label": "≈ peak (front)", "color": "#dc2626", "size": 6}]}
```

The front time and time-to-half-value are fixed by the generator's wave-shaping
resistors and capacitors; defining them as standards lets a transformer tested in
one lab be compared to one tested anywhere — the basis of insulation coordination.

**Next:** coordinating insulation against these surges.
