# Harmonics & total harmonic distortion

Non-linear loads — rectifiers, variable-speed drives, LED drivers, switch-mode
supplies — draw current in pulses, not smooth sinusoids. By Fourier's theorem any
periodic distortion is a sum of a **fundamental** (50/60 Hz) plus **harmonics** at
integer multiples (150 Hz, 250 Hz, …). The odd harmonics (3rd, 5th, 7th) dominate.

A waveform with a strong 3rd and 5th harmonic is visibly "flat-topped" — slide
your eye along the red curve and compare it to the clean fundamental:

```plot
{"title": "Harmonic distortion: fundamental + 3rd + 5th vs pure sine", "xLabel": "time (rad)", "yLabel": "current (pu)", "xRange": [0, 12.6], "yRange": [-1.6, 1.6], "grid": true, "functions": [{"expr": "sin(x)", "label": "fundamental", "color": "#2563eb"}, {"expr": "sin(x)+0.3*sin(3*x)+0.2*sin(5*x)", "label": "distorted (3rd+5th)", "color": "#dc2626"}]}
```

We quantify this with **total harmonic distortion**:

$$\mathrm{THD} = \frac{\sqrt{\sum_{h\ge 2} V_h^2}}{V_1},$$

the RMS of all harmonics over the fundamental. Standards (IEEE 519) cap voltage
THD around **5%** at the point of common coupling. Harmonics overheat
transformers and neutral conductors, trip breakers and corrupt metering.

**Next:** reactive power and power factor.
