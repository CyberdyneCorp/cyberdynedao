
# Homeostasis and feedback control

**Physiology** studies how living systems function. Its organising principle is
**homeostasis**: the active maintenance of a roughly constant internal
environment (the *milieu intérieur* of Claude Bernard) despite a changing
outside world. Regulated variables — core temperature near 37 °C, arterial
$pH$ near 7.40, plasma glucose, osmolality near 290 mOsm/kg — are held within
narrow bands.

Control loops have a **sensor** (e.g. carotid baroreceptors), an **integrating
centre** (often the hypothalamus or medulla), and **effectors** (muscles,
glands). Most loops use **negative feedback**: a deviation from the set point
triggers a response that opposes it, returning the variable toward target. A
few use **positive feedback** (oxytocin in labour, the action-potential
upstroke), which amplifies and must be terminated by an external event.

The corrected variable typically relaxes back exponentially toward its set
point, error decaying as $e^{-kt}$.

```mermaid
flowchart LR
  S[Stimulus: variable rises] --> R[Sensor / receptor]
  R --> C[Integrating centre]
  C --> E[Effector]
  E --> O[Response opposes change]
  O -->|negative feedback| S
```

```plot
{"title": "Error decay after a homeostatic disturbance", "xLabel": "time", "yLabel": "deviation from set point", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "negative feedback", "color": "#2563eb"}]}
```

**Next:** the cell membrane and the resting potential.
