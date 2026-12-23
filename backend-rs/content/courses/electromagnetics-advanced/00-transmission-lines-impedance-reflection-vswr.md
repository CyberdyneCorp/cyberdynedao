# Transmission lines: impedance, reflection & VSWR

Once a cable is a significant fraction of a wavelength long, you can no longer
treat it as a simple wire - voltage and current become **waves** that travel,
reflect, and interfere. This is the world of RF.

## The telegrapher equations

Model the line as a ladder of tiny series inductance $L$ and shunt capacitance
$C$ per unit length. The voltage and current obey coupled wave equations - the
**telegrapher equations** - and propagate at $v = 1/\sqrt{LC}$.

```mermaid
flowchart LR
  IN["source"] --> S1["L dz"] --> N1(("node"))
  N1 --> C1["C dz to ground"]
  N1 --> S2["L dz"] --> N2(("node")) --> LOAD["load ZL"]
```

## Characteristic impedance Z0

A wave travelling down the line sees a fixed ratio of voltage to current, the
**characteristic impedance**:

$$Z_0 = \sqrt{\frac{L}{C}}.$$

For coax this is set by the conductor geometry and dielectric - hence the
familiar **50 ohm** (RF/test) and **75 ohm** (video/antenna) cables.

## Reflection coefficient

If the load $Z_L$ does not equal $Z_0$, part of the wave **bounces back**:

$$\Gamma = \frac{Z_L - Z_0}{Z_L + Z_0}.$$

A matched load ($Z_L = Z_0$) gives $\Gamma = 0$ - no reflection. An open or short
gives $|\Gamma| = 1$ - total reflection. Slide the load and watch $\Gamma$ swing
from -1 (short) through 0 (matched) to +1 (open):

```plot
{"title": "Reflection coefficient vs load (slide Z0)", "xLabel": "load impedance ZL (ohm)", "yLabel": "reflection coefficient", "xRange": [0, 200], "yRange": [-1.1, 1.1], "grid": true, "controls": [{"name": "Z0", "range": [25, 100], "value": 50, "label": "line impedance Z0 (ohm)"}], "functions": [{"expr": "(x - Z0)/(x + Z0)", "label": "gamma = (ZL - Z0)/(ZL + Z0)"}]}
```

## VSWR and standing waves

Forward and reflected waves interfere to make a **standing wave**; the ratio of
its max to min voltage is the **Voltage Standing Wave Ratio**:

$$\text{VSWR} = \frac{1 + |\Gamma|}{1 - |\Gamma|}.$$

VSWR = 1 is perfect; antenna installers aim for under ~1.5 (about 4% reflected
power). Slide the mismatch and watch VSWR blow up as $|\Gamma| \to 1$:

```plot
{"title": "VSWR explodes as reflection approaches 1", "xLabel": "|reflection coefficient|", "yLabel": "VSWR", "xRange": [0, 0.95], "yRange": [1, 40], "grid": true, "functions": [{"expr": "(1 + x)/(1 - x)", "label": "VSWR"}]}
```

## Where this shows up

This is the daily bread of **RF/microwave** design: matching antennas to
transmitters (a high VSWR can damage a transmitter), high-speed **PCB traces**
(controlled-impedance routing of USB/HDMI/Ethernet), and **cable TV/internet**
distribution.

```matlab
Z0 = 50; ZL = 75;
gamma = (ZL - Z0)/(ZL + Z0);      % 0.2
vswr = (1 + abs(gamma))/(1 - abs(gamma));  % 1.5
```

```python
Z0, ZL = 50, 75
gamma = (ZL - Z0)/(ZL + Z0)       # 0.2
vswr = (1 + abs(gamma))/(1 - abs(gamma))   # 1.5
```

**Next:** the graphical tool that tames all this - the Smith chart.
