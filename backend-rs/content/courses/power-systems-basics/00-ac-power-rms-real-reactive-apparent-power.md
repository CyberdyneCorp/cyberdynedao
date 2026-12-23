# AC power: RMS, real, reactive & apparent power

The grid runs on **alternating current**: voltage and current are sinusoids that
swing positive and negative 50 or 60 times a second. To talk about "how much"
voltage a wiggling sinusoid has, we use the **RMS** (root-mean-square) value:

$$V_{rms} = \frac{V_{peak}}{\sqrt{2}}, \qquad I_{rms} = \frac{I_{peak}}{\sqrt{2}}.$$

When your wall outlet reads "230 V" or "120 V", that is the RMS value - the peak
is about 1.41 times higher.

## When current lags voltage

In a resistor, current and voltage stay in step. But motors, transformers, and
fluorescent ballasts are **inductive**: their current **lags** the voltage by a
phase angle $\phi$. Slide the angle and watch the current sinusoid slide:

```plot
{"title": "Voltage and a lagging current (slide the phase angle)", "xLabel": "angle (rad)", "yLabel": "instantaneous value", "xRange": [0, 6.2832], "yRange": [-1.6, 1.6], "grid": true, "controls": [{"name": "phi", "range": [0, 1.4], "value": 0.7, "label": "phase lag phi (rad)"}], "functions": [{"expr": "sin(x)", "label": "voltage", "color": "#2563eb"}, {"expr": "sin(x - phi)", "label": "current (lags)", "color": "#dc2626"}]}
```

## The three powers

That phase lag splits power into three quantities:

| Power | Symbol | Unit | Meaning |
|-------|--------|------|---------|
| Real (active) | $P$ | watt (W) | actually does work / heat |
| Reactive | $Q$ | volt-ampere reactive (var) | sloshes back and forth, no net work |
| Apparent | $S$ | volt-ampere (VA) | what the wires and transformer must carry |

$$P = V_{rms} I_{rms}\cos\phi, \quad Q = V_{rms} I_{rms}\sin\phi, \quad
S = V_{rms} I_{rms}.$$

The **power factor** is $\text{pf} = \cos\phi = P/S$. A pf of 1.0 means all the
current does useful work; a pf of 0.7 means the wires carry 1.4x more current
than the real power needs.

## Why your utility cares

A factory full of motors at pf 0.8 draws far more current than its kilowatts
suggest, heating the cables and forcing bigger transformers. Utilities bill large
customers a **power-factor penalty** to push them toward pf near 1.

```matlab
Vpk = 325; Vrms = Vpk/sqrt(2);     % ~230 V
Irms = 10; phi = acos(0.8);        % pf = 0.8 lagging
P = Vrms*Irms*cos(phi);            % real power (W)
Q = Vrms*Irms*sin(phi);            % reactive power (var)
S = Vrms*Irms;                     % apparent power (VA)
```

```python
import numpy as np
Vpk = 325; Vrms = Vpk/np.sqrt(2)   # ~230 V
Irms = 10; phi = np.arccos(0.8)    # pf = 0.8 lagging
P = Vrms*Irms*np.cos(phi)          # real power (W)
Q = Vrms*Irms*np.sin(phi)          # reactive power (var)
S = Vrms*Irms                      # apparent power (VA)
```

**Next:** the power triangle and correcting a bad power factor.
