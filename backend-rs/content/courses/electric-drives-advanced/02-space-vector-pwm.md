# Space-vector PWM

FOC produces a desired stator voltage *vector*. **Space-vector PWM (SVPWM)** is
the modern way to synthesise it, using the inverter's switching states more
efficiently than sine-triangle PWM.

The three-leg inverter has $2^3 = 8$ switching states: **six active vectors**
($V_1\ldots V_6$) at the corners of a hexagon, plus **two zero vectors** ($V_0,
V_7$) at the centre. Any reference vector $V^*$ inside the hexagon is produced by
**time-averaging** the two adjacent active vectors plus a zero vector over each
switching period:

$$V^* = \frac{t_1}{T_s}V_k + \frac{t_2}{T_s}V_{k+1}
       + \frac{t_0}{T_s}V_0.$$

```plot
{"title": "SVPWM hexagon: reference synthesised from adjacent vectors", "xLabel": "α-axis", "yLabel": "β-axis", "xRange": [-1.2, 1.2], "yRange": [-1.2, 1.2], "points": [{"x": 1, "y": 0, "label": "V1", "color": "#2563eb", "size": 6}, {"x": 0.5, "y": 0.866, "label": "V2", "color": "#2563eb", "size": 6}, {"x": -0.5, "y": 0.866, "label": "V3", "color": "#2563eb", "size": 6}, {"x": -1, "y": 0, "label": "V4", "color": "#2563eb", "size": 6}, {"x": -0.5, "y": -0.866, "label": "V5", "color": "#2563eb", "size": 6}, {"x": 0.5, "y": -0.866, "label": "V6", "color": "#2563eb", "size": 6}, {"x": 0, "y": 0, "label": "V0/V7 (zero)", "color": "#94a3b8", "size": 5}, {"x": 0.55, "y": 0.35, "label": "V* reference", "color": "#dc2626", "size": 7}]}
```

Why SVPWM wins over sine-triangle PWM:

- **~15% more voltage** — it reaches a higher fundamental output from the same DC
  link (the largest inscribed circle in the hexagon), giving more speed before
  field weakening.
- **Lower harmonic distortion** and reduced switching loss from optimal placement
  of the zero vector.
- It maps naturally onto the $\alpha\beta$ voltage that FOC already produces.

The reference must stay inside the inscribed circle to remain in the **linear**
region; pushing into the hexagon corners enters **overmodulation**, trading
distortion for extra voltage.

**Next:** an alternative that skips the current loops entirely — DTC.
