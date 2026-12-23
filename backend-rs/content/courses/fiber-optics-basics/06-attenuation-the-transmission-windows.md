# Attenuation & the transmission windows

Even the best glass slowly absorbs and scatters light. **Attenuation** is
measured in **decibels per kilometre**, and power falls *exponentially* with
distance:

$$P(L) = P_0\,10^{-\alpha L/10}, \qquad \alpha \approx 0.2\,\text{dB/km at }1550\,\text{nm}.$$

Loss depends strongly on **wavelength**. Two effects fight: **Rayleigh
scattering** falls as $1/\lambda^4$ (worse at short wavelengths), while
**infrared absorption** rises at long wavelengths. Between them sit low-loss
**transmission windows**, with a historical **water-absorption peak** near
$1383\,$nm. The minimum near $1550\,$nm (the **C-band**) is why long-haul systems
live there:

```plot
{"title": "Fiber attenuation vs wavelength (approx, with windows)", "xLabel": "wavelength (nm)", "yLabel": "attenuation (dB/km)", "xRange": [800, 1700], "yRange": [0, 3], "functions": [{"expr": "0.2 + 7e10/(x^4) + exp((x-1700)/40) + 1.3*exp(-((x-1383)/22)^2)", "label": "total loss α(λ)", "color": "#2563eb"}], "points": [{"x": 850, "y": 1.94, "label": "1st window 850 nm", "color": "#16a34a", "size": 6}, {"x": 1310, "y": 0.44, "label": "2nd window 1310 nm (zero dispersion)", "color": "#f59e0b", "size": 6}, {"x": 1550, "y": 0.21, "label": "3rd window 1550 nm (min loss)", "color": "#dc2626", "size": 6}]}
```

- **850 nm** — first window, cheap sources, used with MMF in datacenters.
- **1310 nm** — second window, where standard fiber has near-**zero chromatic
  dispersion**.
- **1550 nm** — third window, **minimum loss** and where optical amplifiers work;
  the backbone of long-haul.

Low loss is why a fiber can run $80$–$100\,$km between amplifiers. The exact
windows set which lasers and which fiber a system designer picks.

**Next:** the source end — how we turn bits into light.
