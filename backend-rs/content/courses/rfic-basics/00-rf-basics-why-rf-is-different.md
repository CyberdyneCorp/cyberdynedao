# RF basics: why RF is different

At low frequencies a wire is just a wire — a node has one voltage. At **radio
frequencies** that breaks down. The dividing line is the **wavelength**

$$\lambda = \frac{c}{f}.$$

At $1\,\text{GHz}$, $\lambda \approx 30\,\text{cm}$ in free space (less on a PCB or
chip). Once a wire is a non-trivial fraction of $\lambda$ long, the voltage and
current **vary along it** — the circuit is **distributed**, not lumped.

Consequences that define RF design:

- **Parasitics dominate.** A bond wire is an inductor; a pad is a capacitor; a
  trace is a transmission line. These are the circuit, not afterthoughts.
- **Power, not just voltage, matters.** We deliver power into a load, so
  **impedance matching** (usually to $50\,\Omega$) becomes central.
- **Reflections** appear whenever impedances are mismatched.

The plot shows a $1\,\text{GHz}$ wave frozen in time along a line: at the marked
quarter-wavelength point the signal is already a quarter-cycle out of phase with
the source — the line has *length*, electrically.

```plot
{"title": "A 1 GHz wave along a transmission line (λ ≈ 30 cm)", "xLabel": "position along line (cm)", "yLabel": "voltage (V)", "xRange": [0, 60], "yRange": [-1.2, 1.2], "functions": [{"expr": "cos(2*pi*x/30)", "label": "V(position)", "color": "#2563eb"}], "points": [{"x": 7.5, "y": 0, "label": "λ/4 (90° phase shift)", "color": "#dc2626", "size": 7}, {"x": 30, "y": 1, "label": "λ (one full cycle)", "color": "#16a34a", "size": 6}]}
```

Everything in this track follows from one idea: **at RF, geometry is circuitry.**

**Next:** the language of RF levels — decibels and dBm.
