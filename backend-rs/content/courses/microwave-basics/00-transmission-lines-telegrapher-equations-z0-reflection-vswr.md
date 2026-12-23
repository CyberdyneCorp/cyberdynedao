# Transmission lines: telegrapher equations, Z0, reflection & VSWR

At low frequency a wire is just a wire. But when the signal **wavelength**
becomes comparable to the wire length, voltage and current vary *along* the line
and the wire becomes a **transmission line** - the central object of microwave
engineering. The rule of thumb: treat a line as "long" once it exceeds about
$\lambda/10$. At 2.4 GHz, $\lambda \approx 12.5$ cm, so even a few centimeters
of trace matters.

## The telegrapher equations

Model the line as a ladder of tiny series inductance $L$ and resistance $R$ with
shunt capacitance $C$ and conductance $G$ per unit length. Kirchhoff on an
infinitesimal segment gives the **telegrapher equations**:

$$\frac{\partial v}{\partial z} = -L\,\frac{\partial i}{\partial t} - R\,i,
\qquad
\frac{\partial i}{\partial z} = -C\,\frac{\partial v}{\partial t} - G\,v.$$

For a **lossless** line ($R = G = 0$) these combine into the wave equation:
signals propagate at $v_p = 1/\sqrt{LC}$ in both directions.

## Characteristic impedance Z0

A wave traveling down the line sees a fixed ratio of voltage to current, the
**characteristic impedance**:

$$Z_0 = \sqrt{\frac{R + j\omega L}{G + j\omega C}} \;\xrightarrow{\text{lossless}}\;
\sqrt{\frac{L}{C}}.$$

This is why coax comes in **50 ohm** (power-handling compromise) and **75 ohm**
(low-loss, used for TV/video) flavors.

## Reflection coefficient and VSWR

Terminate the line in a load $Z_L$. Unless $Z_L = Z_0$, part of the wave
**reflects** back. The **reflection coefficient** at the load is

$$\Gamma = \frac{Z_L - Z_0}{Z_L + Z_0}, \qquad |\Gamma| \le 1.$$

The forward and reflected waves interfere to make a **standing wave**, whose
peak-to-trough ratio is the **voltage standing-wave ratio**:

$$\text{VSWR} = \frac{1 + |\Gamma|}{1 - |\Gamma|}.$$

A perfect match has $\Gamma = 0$, VSWR $= 1$. Slide the load resistance and watch
VSWR blow up as it departs from 50 ohm:

```plot
{"title": "VSWR vs load resistance on a 50 ohm line (slide Z0)", "xLabel": "load resistance RL (ohm)", "yLabel": "VSWR", "xRange": [1, 300], "yRange": [1, 10], "grid": true, "controls": [{"name": "Z0", "range": [25, 100], "value": 50, "label": "line impedance Z0 (ohm)"}], "functions": [{"expr": "(1 + abs((x-Z0)/(x+Z0)))/(1 - abs((x-Z0)/(x+Z0)))", "label": "VSWR"}]}
```

## Real applications

- **Coaxial cable** feeding an antenna: a bad match wastes transmit power and can
  damage the power amplifier.
- **PCB microstrip** routing a 5 GHz Wi-Fi signal across a board.
- **Cable TV** distribution on 75 ohm coax.

```matlab
Z0 = 50; ZL = 75;
Gamma = (ZL - Z0)/(ZL + Z0);          % 0.2
VSWR  = (1 + abs(Gamma))/(1 - abs(Gamma));  % 1.5
RL_dB = -20*log10(abs(Gamma));        % return loss ~ 14 dB
```

```python
import numpy as np
Z0, ZL = 50, 75
Gamma = (ZL - Z0)/(ZL + Z0)           # 0.2
VSWR = (1 + abs(Gamma))/(1 - abs(Gamma))   # 1.5
RL_dB = -20*np.log10(abs(Gamma))      # return loss ~ 14 dB
```

> **Practical insight:** the load impedance also **rotates** as you move down the
> line; what the source sees depends on line length. That rotation is exactly
> what the Smith chart visualizes - the next lesson.

**Next:** the Smith chart - the RF engineer's slide rule.
