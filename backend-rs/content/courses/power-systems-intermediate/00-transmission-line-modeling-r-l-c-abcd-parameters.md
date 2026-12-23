# Transmission line modeling: R, L, C & ABCD parameters

A transmission line is not just a wire - it has resistance $R$, series
inductance $L$, and shunt capacitance $C$ distributed along every meter. These
**line parameters** decide how voltage and current change from the sending to the
receiving end.

| Parameter | Cause | Effect |
|-----------|-------|--------|
| Series $R$ | conductor resistance | real-power loss, heating |
| Series $L$ | magnetic field around conductors | voltage drop, limits power transfer |
| Shunt $C$ | electric field between conductors/ground | charging current, voltage rise |

## Short, medium & long line models

How much detail you need depends on length (at 50/60 Hz):

- **Short** (< 80 km): ignore $C$. Just series $Z = R + j\omega L$.
- **Medium** (80-250 km): lump the shunt $C$ into two halves at each end - the
  **nominal pi model**.
- **Long** (> 250 km): the parameters are truly distributed; use hyperbolic
  functions of the line length.

```mermaid
flowchart LR
  VS["sending end Vs"] --> Z["series R + jwL"]
  Z --> VR["receiving end Vr"]
  VS --> C1["C/2 shunt"]
  VR --> C2["C/2 shunt"]
```

## The ABCD parameters

Any two-port line is summarized by four constants relating the two ends:

$$\begin{bmatrix} V_s \\ I_s \end{bmatrix} =
\begin{bmatrix} A & B \\ C & D \end{bmatrix}
\begin{bmatrix} V_r \\ I_r \end{bmatrix}.$$

For a lossless short line, $A = D = 1$, $B = jX$, $C = 0$. The transferred
**real power** over a line of reactance $X$ between voltages $V_s$ and $V_r$ with
angle difference $\delta$ is the famous power-transfer equation:

$$P = \frac{V_s V_r}{X}\sin\delta.$$

Power flows from the **leading** to the **lagging** angle, and peaks at
$\delta = 90^\circ$. Slide the line reactance:

```plot
{"title": "Power transfer P = Vs Vr sin(delta) / X (slide reactance X)", "xLabel": "angle difference delta (deg)", "yLabel": "power (pu)", "xRange": [0, 180], "yRange": [0, 2.2], "grid": true, "controls": [{"name": "X", "range": [0.5, 2], "value": 1, "label": "line reactance X (pu)"}], "functions": [{"expr": "sin(rad(x))/X", "label": "P = sin(delta)/X (Vs=Vr=1)"}]}
```

## Real-world example

A 220 km, 400 kV line is modeled as a pi-section in every planning tool. Its
**surge impedance loading** (the natural power level where reactive production
and consumption balance) is a key planning number; loaded below it the line's
capacitance dominates and the receiving voltage can rise *above* the sending
voltage - the **Ferranti effect**, real on lightly loaded long lines.

```matlab
R = 0.05; L = 1e-3; C = 12e-9; len = 200; w = 2*pi*50;
Z = (R + 1j*w*L)*len;              % series impedance
Y = 1j*w*C*len;                    % shunt admittance
A = 1 + Z*Y/2; B = Z;              % nominal-pi ABCD
Cc = Y*(1 + Z*Y/4); D = A;
```

```python
import numpy as np
R, L, C, length, w = 0.05, 1e-3, 12e-9, 200, 2*np.pi*50
Z = (R + 1j*w*L)*length            # series impedance
Y = 1j*w*C*length                  # shunt admittance
A = 1 + Z*Y/2; B = Z               # nominal-pi ABCD
Cc = Y*(1 + Z*Y/4); D = A
```

**Next:** wire the lines into a network and solve the power flow.
