# Dispersion: modal, chromatic & PMD

Attenuation weakens a pulse; **dispersion spreads it in time** until adjacent bits
overlap. Three mechanisms:

- **Modal dispersion** (MMF only): different modes travel different path lengths,
  so they arrive at different times. Eliminated by single-mode fiber.
- **Chromatic dispersion** (CD): a real source has a spread of wavelengths, and
  each travels at a slightly different speed. Broadening scales with the
  **dispersion parameter** $D$ $[\text{ps}/(\text{nm}\cdot\text{km})]$, the
  source linewidth $\Delta\lambda$ and length $L$:
  $$\Delta t_{CD} = D\,L\,\Delta\lambda.$$
  Standard fiber has $D \approx 0$ near $1310\,$nm and $D \approx 17\,\text{ps/(nm·km)}$
  at $1550\,$nm.
- **Polarization-mode dispersion (PMD)**: tiny asymmetries split the two
  polarizations; it grows only as $\sqrt{L}$ but limits the very highest rates.

A pulse of initial width $T_0$ broadens; the wider it gets, the more it leaks into
neighbouring bit slots. Increase the link length and watch the output pulse
flatten and spread:

```plot
{"title": "Chromatic dispersion broadens a pulse with distance", "xLabel": "time (a.u.)", "yLabel": "amplitude", "xRange": [-6, 6], "yRange": [0, 1.1], "controls": [{"name": "L", "range": [0, 100], "value": 0, "step": 5, "label": "fiber length L (km)"}], "functions": [{"expr": "exp(-x^2/(1 + 0.0016*L*L))/sqrt(1 + 0.0016*L*L)", "label": "pulse after L km", "color": "#2563eb"}], "points": [{"x": 0, "y": 1, "label": "input pulse (L = 0)", "color": "#dc2626", "size": 6}]}
```

Once $\Delta t$ approaches a bit period, bits blur into one another
(intersymbol interference). Dispersion, not loss, sets the reach of high-speed
links — which leads straight to the bit-rate*distance limit.

**Next:** budgeting the power that survives the link.
