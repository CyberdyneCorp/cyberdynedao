# Measurement of high voltages

You cannot wire a megavolt straight into an instrument, so HV is measured by
**scaling it down** or by a **calibrated gap**.

**Dividers** tap a known fraction of the voltage:

- A **resistive divider** ($V_{\text{out}} = V\,R_2/(R_1+R_2)$) suits DC and
  low-frequency AC, but its stray capacitance distorts fast transients.
- A **capacitive divider** ($V_{\text{out}} = V\,C_1/(C_1+C_2)$) handles AC and
  fast impulses well.
- A **mixed / damped capacitive divider** is the standard for impulse work,
  keeping the ratio flat over a wide bandwidth so the measured waveshape is true.

**Sphere gaps** give an *absolute* reference: two metal spheres flash over at a
voltage fixed by their diameter and spacing (tabulated in the standards), so a
sphere gap calibrates everything else without needing a divider's accuracy.

The peak field at the sphere surface rises as the gap shrinks, so breakdown
voltage grows with spacing but **less than linearly** once the gap approaches the
sphere diameter (the field stops being uniform):

```plot
{"title": "Sphere-gap flashover vs spacing (saturates as gap nears sphere size)", "xLabel": "gap spacing (relative to sphere diameter)", "yLabel": "breakdown voltage (relative)", "xRange": [0.05, 2], "yRange": [0, 3], "functions": [{"expr": "3*x/(1 + 0.9*x)", "label": "V_b(spacing)", "color": "#2563eb"}], "points": [{"x": 0.5, "y": 1.03, "label": "near-uniform field", "color": "#16a34a", "size": 6}, {"x": 2, "y": 2.14, "label": "field non-uniform, saturating", "color": "#dc2626", "size": 6}]}
```

A measurement is only as good as its bandwidth: the divider must reproduce the
**waveshape**, not just the peak — which is what the next lesson is about.

**Next:** the standard impulse waveforms.
