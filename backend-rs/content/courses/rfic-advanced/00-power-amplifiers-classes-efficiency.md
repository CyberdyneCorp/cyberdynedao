# Power amplifiers: classes & efficiency

The **power amplifier (PA)** delivers the transmit signal to the antenna and
usually burns the most power on the chip — so its **efficiency** matters as much
as its linearity. The two clash, and the **class** names the chosen point on that
trade-off, set largely by the **conduction angle** (how much of each RF cycle the
device conducts).

- **Class A** — conducts the full $360^{\circ}$. Most linear, but theoretical max
  drain efficiency only $50\%$ (and far less backed off).
- **Class B** — $180^{\circ}$; max efficiency $\approx 78.5\%$, with crossover
  distortion.
- **Class AB** — between A and B; the practical default for *linear* PAs.
- **Class C** — $<180^{\circ}$; higher efficiency, non-linear (constant-envelope
  signals only).
- **Switching classes D, E, F** — the transistor is a *switch*, not an amplifier;
  ideally $100\%$ efficient (Class E shapes the voltage to avoid switching loss,
  Class F shapes harmonics into a square wave). Highest efficiency, hardest to
  keep linear.

```mermaid
flowchart LR
  LIN["linear: Class A → AB → B (efficiency ↑, linearity ↓)"]
  LIN --> NL["Class C (constant-envelope only)"]
  NL --> SW["switching: Class D / E / F (≈100% ideal, non-linear)"]
```

The plot shows the canonical curve: drain efficiency rises as conduction angle
shrinks (toward Class C/switching), trading off the linearity you keep at Class A.

```plot
{"title": "PA efficiency rises as conduction angle shrinks", "xLabel": "conduction angle (degrees)", "yLabel": "max drain efficiency (%)", "xRange": [120, 360], "yRange": [40, 100], "functions": [{"expr": "50 + 0.18*(360-x)", "label": "efficiency trend", "color": "#2563eb"}], "points": [{"x": 360, "y": 50, "label": "Class A (50%)", "color": "#dc2626", "size": 6}, {"x": 180, "y": 78, "label": "Class B (78.5%)", "color": "#16a34a", "size": 6}]}
```

**Next:** keeping a PA linear *and* efficient — linearization.
