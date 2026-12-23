# The rotating field & space vectors: Clarke & Park transforms

Three time-varying phase currents are awkward to control. The breakthrough behind
modern drives is to repackage them as **one space vector**, then view it from a
frame that **rotates with the rotor** so the AC quantities become **DC** - much
easier to regulate. Two transforms do this.

## Clarke transform: 3 phases -> 2 axes (alpha-beta)

The Clarke transform collapses the three 120-degree phase quantities into an
equivalent two-axis (alpha, beta) **stationary** frame:

$$i_\alpha = i_a, \qquad i_\beta = \frac{1}{\sqrt{3}}(i_b - i_c).$$

The space vector $i_\alpha + j i_\beta$ traces a **circle** for a balanced set -
it *is* the rotating field. Press Play to watch the tip rotate:

```plot
{"title": "Clarke: balanced currents form a rotating space vector (circle)", "xLabel": "i-alpha", "yLabel": "i-beta", "xRange": [-1.3, 1.3], "yRange": [-1.3, 1.3], "grid": true, "animate": {"param": "t", "range": [0, 6.2832], "label": "electrical angle"}, "parametric": [{"x": "cos(t)", "y": "sin(t)", "range": [0, 6.2832], "label": "vector locus", "color": "#94a3b8"}], "points": [{"xExpr": "cos(t)", "yExpr": "sin(t)", "label": "space vector", "color": "#dc2626", "size": 7, "trail": true}]}
```

## Park transform: spin the frame (alpha-beta -> d-q)

Now rotate the axes at the rotor angle $\theta$ so they spin **with** the field.
In this **d-q** frame the space vector stops moving - the AC becomes DC:

$$\begin{aligned} i_d &= i_\alpha\cos\theta + i_\beta\sin\theta, \\ i_q &= -i_\alpha\sin\theta + i_\beta\cos\theta. \end{aligned}$$

The two new currents have beautiful physical meaning:

- **$i_d$** (direct axis) - aligned with the rotor flux: the **magnetizing** /
  flux-producing current.
- **$i_q$** (quadrature axis) - 90 degrees ahead: the **torque-producing**
  current.

Slide the rotor angle and watch a fixed stationary vector resolve into different
$i_d$ / $i_q$ components:

```plot
{"title": "Park: same vector seen from a frame rotating by theta (slide theta)", "xLabel": "angle (rad)", "yLabel": "current component", "xRange": [0, 6.2832], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "th", "range": [0, 6.2832], "value": 0, "label": "rotor angle theta (rad)"}], "functions": [{"expr": "cos(x)*cos(th) + sin(x)*sin(th)", "label": "id(theta)", "color": "#2563eb"}, {"expr": "-cos(x)*sin(th) + sin(x)*cos(th)", "label": "iq(theta)", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  ABC["ia ib ic (3-phase AC)"] --> CLK["Clarke"] --> AB["i-alpha i-beta (2-phase AC)"]
  AB --> PARK["Park (rotate by theta)"] --> DQ["id iq (DC in steady state)"]
```

```matlab
ia=1.0; ib=-0.5; ic=-0.5; theta=deg2rad(30);
ialpha = ia;
ibeta  = (ib - ic)/sqrt(3);
id =  ialpha*cos(theta) + ibeta*sin(theta);
iq = -ialpha*sin(theta) + ibeta*cos(theta);
```

```python
import numpy as np
ia, ib, ic, theta = 1.0, -0.5, -0.5, np.deg2rad(30)
ialpha = ia
ibeta = (ib - ic)/np.sqrt(3)
id =  ialpha*np.cos(theta) + ibeta*np.sin(theta)
iq = -ialpha*np.sin(theta) + ibeta*np.cos(theta)
```

> **Real-world insight:** Clarke + Park is the single most important idea in motor
> control - it lets an EV inverter regulate flux and torque as cleanly as a DC
> motor's two knobs. You will build a controller on it in the Advanced course.

**Next:** electronically commutated machines - BLDC & stepper.
