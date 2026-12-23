# Power, energy & sources

Every component either **delivers** or **dissipates** power. For a resistor it's
always dissipated as heat:

$$P = VI = I^2 R = \frac{V^2}{R}.$$

Energy is power over time, $E = \int P\,dt$ - your battery's **watt-hours**, your
electric bill's **kilowatt-hours**.

## Real sources have internal resistance

An ideal voltage source holds $V$ no matter the load; a real battery has
internal resistance $R_s$, so its terminal voltage **sags** under load:
$V_{term} = V - I R_s$. That's why a phone battery reads lower while charging a
big load.

## Maximum power transfer

A source with Thevenin resistance $R_{th}$ delivers the **most power to a load**
when $R_{load} = R_{th}$ (matched). At that point efficiency is only 50% (half
the power heats the source) - so power systems instead aim for $R_{load} \gg
R_{th}$ (high efficiency), while RF and audio often *match* for maximum transfer.

```matlab
Vs = 10; Rs = 50;
RL = 0:1:200;
P  = (Vs.^2 .* RL) ./ (Rs + RL).^2;   % peaks at RL = Rs = 50
[Pmax, k] = max(P);
```

```python
import numpy as np
Vs, Rs = 10, 50
RL = np.arange(0, 200)
P = Vs**2 * RL / (Rs + RL)**2          # peaks at RL = Rs
```

```plot
{"title": "Maximum power transfer: load power peaks at RL = Rs = 50", "xLabel": "load resistance RL (ohm)", "yLabel": "power to load (W)", "xRange": [0, 200], "yRange": [0, 0.55], "grid": true, "functions": [{"expr": "100*x/(50+x)^2", "label": "P(RL)"}]}
```

> **Practical insight:** size resistors by **power**, not just resistance - a
> 1/4 W resistor with 1 W across it burns up. $P = V^2/R$ tells you the rating
> you need.

**Next:** put it together - solve a resistor network in code.
