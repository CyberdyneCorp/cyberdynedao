# The low-noise amplifier (LNA)

The **LNA** is the receiver's first active stage. By Friis it sets the noise
floor, so it must add minimal noise **while** presenting a good input match
(usually $50\,\Omega$) and enough gain to swamp later stages. These goals fight
each other — the input that gives lowest noise is generally *not* $50\,\Omega$.

Common integrated topologies:

- **Common-source with inductive degeneration** — the classic. A source inductor
  creates a *real* input resistance from the transistor's $g_m$ and $C_{gs}$
  **without** adding a noisy physical resistor, letting noise-match and
  power-match coincide. The textbook RFIC LNA.
- **Common-gate** — input impedance $\approx 1/g_m$ gives a naturally broadband
  $50\,\Omega$ match, but a higher noise floor.
- **Resistive / shunt-feedback** — broadband and compact, at some noise cost.

```mermaid
flowchart LR
  RFIN["RF in (50 Ω)"] --> LG["gate inductor L_g"]
  LG --> M1["CS transistor M₁ (g_m)"]
  M1 --> LD["tuned load (LC tank)"]
  LD --> RFOUT["RF out"]
  M1 --> LS["source inductor L_s (real Z_in, no noise R)"]
```

The design knob is **input match vs minimum noise**. The plot sketches noise
figure versus the source impedance seen by the device: $NF$ dips at the
*noise-optimum* source resistance, and the art is nudging that optimum toward
$50\,\Omega$ so one network does both jobs.

```plot
{"title": "LNA noise figure vs source resistance (the matching trade-off)", "xLabel": "source resistance R_S (Ω)", "yLabel": "noise figure NF (dB)", "xRange": [10, 120], "yRange": [0.5, 4], "functions": [{"expr": "1.2 + 0.0006*(x-55)^2", "label": "NF(R_S)", "color": "#2563eb"}], "points": [{"x": 55, "y": 1.2, "label": "noise-optimum R_S", "color": "#16a34a", "size": 7}, {"x": 50, "y": 1.22, "label": "50 Ω (power match)", "color": "#dc2626", "size": 6}]}
```

**Next:** moving signals up and down in frequency — the mixer.
