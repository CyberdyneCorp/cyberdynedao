# DC motor drives & closed-loop speed control

The DC drive is the clearest place to learn closed-loop control because the
physics is linear and decoupled. The armature obeys

$$V_a = R_a i_a + L_a\frac{di_a}{dt} + k_e\,\omega,
\qquad \tau = k_t\, i_a,$$

so **armature voltage sets speed** and **armature current sets torque** — two
independent handles.

A DC drive nests two loops:

- **Inner current loop** — a PI controller forces $i_a$ to follow the torque
  command, by adjusting the chopper duty cycle. Fast (kHz-class).
- **Outer speed loop** — a PI controller turns speed error into the current
  reference. Slower, since speed has mechanical inertia.

```plot
{"title": "Closed-loop speed: response to a step reference", "xLabel": "time (s)", "yLabel": "speed ω (per-unit)", "xRange": [0, 1.2], "yRange": [0, 1.3], "functions": [{"expr": "1 - exp(-6*x)", "label": "well-tuned PI", "color": "#2563eb"}, {"expr": "1 - exp(-2*x)", "label": "sluggish (low gain)", "color": "#94a3b8"}], "points": [{"x": 0, "y": 1, "label": "reference ω*", "color": "#dc2626", "size": 6}]}
```

A higher-gain PI reaches the reference faster but risks overshoot; a low-gain PI
is slow but smooth. The current limit in the inner loop also gives free
**protection**: torque (and heating) can never exceed the set ceiling, which is
why the controller naturally limits acceleration.

**Next:** how the inverter actually synthesises a variable voltage — PWM.
