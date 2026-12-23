\
# Reading a frequency-response specification

A filter **specification** is a contract drawn as a tolerance template the
response must fit inside. Four numbers define it:

- **Passband edge** $\omega_p$ and **maximum passband ripple** $A_p$ (dB) — how
  much the gain may wobble where signal should pass.
- **Stopband edge** $\omega_s$ and **minimum stopband attenuation** $A_s$ (dB) —
  how far down unwanted frequencies must be pushed.

The **transition band** sits between $\omega_p$ and $\omega_s$; the narrower you
demand it, the higher the filter **order** you will need. A response that stays
above $-A_p$ in the passband and below $-A_s$ in the stopband "meets spec":

```plot
{"title": "A spec: stay in the passband, drop below the stopband limit", "xLabel": "ω/ωp", "yLabel": "|H|", "xRange": [0, 4], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1+x^6)", "label": "candidate |H|", "color": "#2563eb"}], "points": [{"x": 1, "y": 0.95, "label": "passband edge ωp", "color": "#16a34a", "size": 6}, {"x": 2, "y": 0.1, "label": "stopband edge ωs (≤ −20 dB)", "color": "#dc2626", "size": 6}]}
```

Reading a spec is the first design step: it tells you the **type** (LP/HP/BP/BS),
the **steepness** (order) and the **flavour** (flat vs rippled vs sharp) before
you choose a single component.

**Next:** the compact mathematical description — H(s).
