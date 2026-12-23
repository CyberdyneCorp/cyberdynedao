# Three-phase systems: wye, delta & balanced power

The grid does not use one sinusoid - it uses **three**, each shifted 120 degrees:

$$v_a = V_m\sin(\omega t),\;
v_b = V_m\sin(\omega t - 120^\circ),\;
v_c = V_m\sin(\omega t + 120^\circ).$$

The three add up to **zero** at every instant, so a balanced three-phase load
needs no return (neutral) current - saving an entire conductor - and delivers
**constant** total power instead of the pulsing power a single phase gives.

```plot
{"title": "Balanced three-phase voltages (sum to zero)", "xLabel": "angle (deg)", "yLabel": "voltage", "xRange": [0, 360], "yRange": [-1.2, 1.2], "grid": true, "functions": [{"expr": "sin(rad(x))", "label": "phase a", "color": "#dc2626"}, {"expr": "sin(rad(x) - 2.0944)", "label": "phase b", "color": "#16a34a"}, {"expr": "sin(rad(x) + 2.0944)", "label": "phase c", "color": "#2563eb"}]}
```

## Wye (Y) and delta (D) connections

Three-phase sources and loads connect two ways:

| | Wye (star) | Delta |
|--|-----------|-------|
| Shape | three legs to a common neutral | three legs in a triangle |
| Line vs phase voltage | $V_{line} = \sqrt{3}\,V_{phase}$ | $V_{line} = V_{phase}$ |
| Line vs phase current | $I_{line} = I_{phase}$ | $I_{line} = \sqrt{3}\,I_{phase}$ |
| Neutral | available | none |

```mermaid
flowchart TB
  subgraph Wye
    NA["a"] --> NN(("neutral"))
    NB["b"] --> NN
    NC["c"] --> NN
  end
  subgraph Delta
    DA["a"] --> DB["b"] --> DC["c"] --> DA
  end
```

The factor $\sqrt{3}\approx 1.732$ shows up everywhere because the 120-degree
phase shift makes line-to-line quantities larger than line-to-neutral ones.

Picture the three phases as a **rotating phasor set**: three vectors 120 degrees
apart spinning together at $\omega t$. Press Play to watch phase a rotate around
the circle - the other two stay locked 120 degrees ahead and behind it:

```plot
{"title": "Rotating phasor: phase a spinning (the others trail 120 deg apart)", "xLabel": "real", "yLabel": "imaginary", "xRange": [-1.3, 1.3], "yRange": [-1.3, 1.3], "grid": true, "animate": {"param": "t", "range": [0, 6.2832], "label": "angle wt (rad)"}, "parametric": [{"x": "cos(s)", "y": "sin(s)", "range": [0, 6.2832], "label": "unit circle", "color": "#94a3b8"}], "points": [{"xExpr": "cos(t)", "yExpr": "sin(t)", "label": "phase a", "color": "#dc2626", "size": 7, "trail": true}, {"xExpr": "cos(t - 2.0944)", "yExpr": "sin(t - 2.0944)", "label": "phase b", "color": "#16a34a", "size": 7, "trail": true}, {"xExpr": "cos(t + 2.0944)", "yExpr": "sin(t + 2.0944)", "label": "phase c", "color": "#2563eb", "size": 7, "trail": true}]}
```

## Balanced three-phase power

For a balanced load the total real power is the same regardless of connection,
and is most usefully written in **line** quantities:

$$P_{3\phi} = \sqrt{3}\,V_{line} I_{line}\cos\phi.$$

## Real-world example

A 400 V (line) three-phase motor drawing 20 A at pf 0.85 delivers
$\sqrt{3}\cdot 400\cdot 20\cdot 0.85 \approx 11.8$ kW. Almost all industrial
power, EV fast chargers, and data-center feeds are three-phase precisely because
three wires carry constant power efficiently.

```matlab
Vline = 400; Iline = 20; pf = 0.85;
P3 = sqrt(3)*Vline*Iline*pf;       % ~11.8 kW
Vphase_wye = Vline/sqrt(3);        % ~231 V
```

```python
import numpy as np
Vline = 400; Iline = 20; pf = 0.85
P3 = np.sqrt(3)*Vline*Iline*pf     # ~11.8 kW
Vphase_wye = Vline/np.sqrt(3)      # ~231 V
```

**Next:** taming the numbers with per-unit and phasors.
