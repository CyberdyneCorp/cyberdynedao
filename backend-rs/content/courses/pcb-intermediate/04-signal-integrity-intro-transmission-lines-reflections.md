# Signal integrity intro: transmission lines & reflections

At low speed a trace is just a wire. But once the signal's **edge** is fast
compared to the time it takes to travel the trace, the trace behaves like a
**transmission line** - and ignoring that gives ringing, overshoot, and false
edges.

## When does a trace become a transmission line?

Rule of thumb: treat a trace as a transmission line when its length exceeds about
**one tenth of the edge's rise distance**. Signals travel at roughly half the
speed of light on FR4 (about $1.5 \times 10^8$ m/s, ~6 ps/mm). A 1 ns edge covers
~150 mm, so traces longer than ~15 mm already matter.

## Characteristic impedance

A transmission line has a **characteristic impedance** $Z_0$ set by its geometry
and dielectric - typically **50 ohm** (single-ended) or **100 ohm** differential.
For a microstrip (trace over a plane) a common approximation is

$$Z_0 \approx \frac{87}{\sqrt{\varepsilon_r + 1.41}}\,
  \ln\!\left(\frac{5.98\,h}{0.8\,w + t}\right),$$

with dielectric height $h$, trace width $w$, copper thickness $t$. **Controlled
impedance** means choosing $w$ and $h$ so $Z_0$ hits the target; the fab guarantees
it. Slide the width and watch $Z_0$ cross 50 ohm:

```plot
{"title": "Microstrip Z0 vs trace width, find the 50 ohm width (slide h)", "xLabel": "trace width w (mm)", "yLabel": "Z0 (ohm)", "xRange": [0.1, 0.8], "yRange": [0, 110], "grid": true, "controls": [{"name": "h", "range": [0.1, 0.35], "value": 0.2, "label": "dielectric height h (mm)"}], "functions": [{"expr": "87/sqrt(5.71)*ln(5.98*h/(0.8*x+0.035))", "label": "Z0"}, {"expr": "50", "label": "50 ohm target", "color": "#dc2626"}]}
```

## Reflections and the reflection coefficient

When a signal meets an impedance change (the line end, a connector, a stub), part
of it **reflects**. The fraction is the **reflection coefficient**:

$$\Gamma = \frac{Z_L - Z_0}{Z_L + Z_0}.$$

- $Z_L = Z_0$ (matched): $\Gamma = 0$, no reflection - clean.
- $Z_L = \infty$ (open): $\Gamma = +1$, full reflection - overshoot/ringing.
- $Z_L = 0$ (short): $\Gamma = -1$, inverted reflection.

Reflections bounce back and forth, distorting the waveform. Slide the load
impedance and watch $\Gamma$ pass through zero at the match:

```plot
{"title": "Reflection coefficient vs load impedance (Z0 = 50)", "xLabel": "load impedance ZL (ohm)", "yLabel": "reflection coefficient", "xRange": [0, 200], "yRange": [-1.1, 1.1], "grid": true, "functions": [{"expr": "(x - 50)/(x + 50)", "label": "Gamma"}, {"expr": "0", "label": "matched", "color": "#16a34a"}]}
```

## Termination: the fix

To kill reflections you **terminate** the line so the load matches $Z_0$:

- **Series termination** - a resistor at the driver ($R_s + Z_{driver} = Z_0$);
  good for point-to-point.
- **Parallel termination** - a resistor at the receiver to ground/Vtt ($= Z_0$);
  good for multi-drop, but burns DC power.

Press Play to launch an edge down the line and watch it travel toward the load
(at the open end it would bounce straight back):

```plot
{"title": "A voltage edge travels down the trace (press Play)", "xLabel": "position along trace", "yLabel": "voltage", "xRange": [0, 10], "yRange": [-0.2, 1.3], "grid": true, "animate": {"param": "t", "range": [0, 10], "label": "time"}, "functions": [{"expr": "(x < t)*1", "label": "wavefront"}], "points": [{"xExpr": "t", "yExpr": "1", "label": "edge", "color": "#dc2626", "size": 6, "trail": true}]}
```

```matlab
Z0 = 50; ZL = 75;
gamma = (ZL - Z0)/(ZL + Z0);       % +0.2 -> 20% reflects
Rseries = Z0 - 20;                 % series term if driver out-Z ~ 20 ohm
```

```python
Z0, ZL = 50, 75
gamma = (ZL - Z0)/(ZL + Z0)        # +0.2
Rseries = Z0 - 20                  # series termination resistor
```

> **Practical insight:** the **edge rate**, not the clock frequency, decides if
> you need to care. A slow 1 MHz clock with a 1 ns edge still rings. Slow your
> edges where you can; terminate where you cannot.

**Next:** routing fast buses - length matching, diff pairs and crosstalk.
