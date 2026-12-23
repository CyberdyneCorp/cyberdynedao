# The Smith chart: impedance, admittance & plotting Gamma

The **Smith chart** is the most iconic tool in RF engineering: a clever map that
turns the messy algebra of complex impedance and reflection into geometry you can
read by eye. It plots the **reflection coefficient** $\Gamma$ inside the unit
circle, and overlays a grid of constant-resistance and constant-reactance curves.

## The mapping

Normalize the load to the line impedance, $z = Z_L/Z_0 = r + jx$. The chart maps

$$\Gamma = \frac{z - 1}{z + 1}$$

into the unit disk $|\Gamma| \le 1$. Key landmarks:

- **Center** ($\Gamma = 0$): a perfect match, $z = 1$ (i.e. $Z_L = Z_0$).
- **Far right** ($\Gamma = +1$): open circuit, $z = \infty$.
- **Far left** ($\Gamma = -1$): short circuit, $z = 0$.
- The **outer circle** ($|\Gamma| = 1$) is pure reactance - total reflection.

The unit circle on which a matched load sits and the constant-$|\Gamma|$ (VSWR)
circle you rotate around:

```plot
{"title": "Smith chart: the unit reflection circle and a VSWR=2 circle", "xLabel": "Re(Gamma)", "yLabel": "Im(Gamma)", "xRange": [-1.2, 1.2], "yRange": [-1.2, 1.2], "grid": true, "parametric": [{"x": "cos(t)", "y": "sin(t)", "range": [0, 6.2832], "label": "|Gamma|=1 (outer rim)", "color": "#94a3b8"}, {"x": "0.3333*cos(t)", "y": "0.3333*sin(t)", "range": [0, 6.2832], "label": "VSWR=2 circle", "color": "#2563eb"}]}
```

## Navigating the chart

- **Moving toward the generator** (down the line, away from the load) rotates the
  point **clockwise** on a constant-$|\Gamma|$ circle. A half wavelength
  ($\lambda/2$) is one full revolution.
- **Adding series reactance** moves you along constant-resistance circles.
- **Adding shunt elements** is easier on the **admittance** ($y = 1/z$) version of
  the chart, which is the impedance chart rotated 180 degrees.

The combined impedance/admittance chart lets you design matching networks by
hopping between constant-R and constant-G circles - the next lesson.

```mermaid
flowchart LR
  ZL["load z = r + jx"] --> MAP["map Gamma = (z-1)/(z+1)"]
  MAP --> PLOT["plot inside unit circle"]
  PLOT --> ROT["rotate clockwise = move toward source"]
```

## Real applications

- **VNA displays** plot measured $S_{11}$ directly on a Smith chart so you see at
  a glance whether a device is matched.
- **Antenna tuning**: watch the marker spiral toward center as you trim a matching
  network.

```matlab
Z0 = 50; ZL = 30 + 40j;
z = ZL/Z0;
Gamma = (z - 1)/(z + 1);          % plot this point on the chart
VSWR = (1+abs(Gamma))/(1-abs(Gamma));
```

```python
import numpy as np
Z0, ZL = 50, 30 + 40j
z = ZL/Z0
Gamma = (z - 1)/(z + 1)           # plot on the chart
VSWR = (1+abs(Gamma))/(1-abs(Gamma))
```

> **Practical insight:** even with modern software, engineers think in Smith-chart
> moves - "add a shunt cap to slide along this G circle, then a series inductor up
> to center." It encodes the physics of matching in pure geometry.

**Next:** actually matching the load - quarter-wave, stubs, and L-networks.
