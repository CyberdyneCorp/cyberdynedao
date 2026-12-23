# Three-phase fundamentals: phasors, line vs phase & power

Almost all generation, transmission, and large motors use **three-phase** AC:
three sinusoidal voltages of equal amplitude, each shifted by **120 degrees**. It
delivers smoother power and uses copper more efficiently than single phase.

$$v_a = V_m\cos(\omega t), \; v_b = V_m\cos(\omega t - 120^\circ), \; v_c = V_m\cos(\omega t + 120^\circ).$$

The three add to **zero** at every instant - the deep fact that makes three-phase
work (the neutral carries no current in a balanced system). Watch all three:

```plot
{"title": "Balanced three-phase voltages sum to zero (slide frequency)", "xLabel": "time (ms)", "yLabel": "voltage (V)", "xRange": [0, 40], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "f", "range": [25, 60], "value": 50, "label": "frequency f (Hz)"}], "functions": [{"expr": "cos(2*pi*f*x/1000)", "label": "phase a", "color": "#dc2626"}, {"expr": "cos(2*pi*f*x/1000 - 2.0944)", "label": "phase b", "color": "#16a34a"}, {"expr": "cos(2*pi*f*x/1000 + 2.0944)", "label": "phase c", "color": "#2563eb"}]}
```

## Phasors: the rotating snapshot

Each phase is a **phasor** - an arrow of length $V_m$ at a fixed angle, all
spinning together at $\omega$. The three sit 120 degrees apart on a circle. Press
Play to watch the phase-a phasor rotate around the unit circle:

```plot
{"title": "Phasor rotating at angular frequency omega", "xLabel": "real", "yLabel": "imag", "xRange": [-1.3, 1.3], "yRange": [-1.3, 1.3], "grid": true, "animate": {"param": "t", "range": [0, 6.2832], "label": "phase angle"}, "parametric": [{"x": "cos(t)", "y": "sin(t)", "range": [0, 6.2832], "label": "unit circle", "color": "#94a3b8"}], "points": [{"xExpr": "cos(t)", "yExpr": "sin(t)", "label": "phasor tip", "color": "#dc2626", "size": 7, "trail": true}]}
```

## Line vs phase, and three-phase power

Connect the three coils in **wye (Y)** or **delta**. The relationships everyone
must memorise:

| Connection | Voltage | Current |
|------------|---------|---------|
| **Wye (Y)** | $V_{line} = \sqrt{3}\,V_{phase}$ | $I_{line} = I_{phase}$ |
| **Delta** | $V_{line} = V_{phase}$ | $I_{line} = \sqrt{3}\,I_{phase}$ |

Total three-phase real power, in line quantities, is

$$P = \sqrt{3}\,V_{line} I_{line} \cos\phi,$$

where $\cos\phi$ is the **power factor**. Unlike single phase, **instantaneous**
three-phase power is constant - no 100/120 Hz pulsation - which is why big motors
run so smoothly.

```matlab
Vline = 400; Iline = 10; pf = 0.85;
Vphase = Vline/sqrt(3);             % wye -> 231 V
P = sqrt(3)*Vline*Iline*pf;         % three-phase real power (W)
```

```python
import numpy as np
Vline, Iline, pf = 400, 10, 0.85
Vphase = Vline/np.sqrt(3)           # wye -> 231 V
P = np.sqrt(3)*Vline*Iline*pf       # three-phase real power
```

> **Real-world insight:** "400 V three-phase" in a factory is 230 V per phase to
> neutral (wye) - the same wiring feeds single-phase office sockets and the big
> three-phase motors on the shop floor from one supply.

**Next:** spin those three phases into a moving field.
