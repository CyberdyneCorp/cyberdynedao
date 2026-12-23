# Power distribution & decoupling

A chip does not draw a steady current - it draws **bursts** every clock edge as
millions of transistors switch. The job of the **power distribution network
(PDN)** is to deliver those bursts with the supply voltage barely moving.

## Why a plane is not enough

The supply travels from a regulator through copper to the chip. Every centimetre
of trace has **inductance**, and inductance fights *changes* in current:

$$v = L\,\frac{di}{dt}.$$

When the chip suddenly demands current, that $L\,di/dt$ drops the local voltage -
a **voltage droop** or **ground bounce**. At gigahertz clocks the regulator is far
too slow and too far away to help on the nanosecond timescale.

## Decoupling capacitors: a local energy reservoir

A **decoupling (bypass) capacitor** placed right at the chip's power pin is a
tiny, fast battery: it dumps charge in nanoseconds to cover the burst, then the
slower plane and regulator refill it. The closer the cap, the lower the loop
inductance, the better it works - which is why placement (Basics) matters.

```mermaid
flowchart LR
  REG["regulator (slow, far)"] --> PLANE["power plane"]
  PLANE --> CAP["decoupling cap (fast, local)"]
  CAP --> CHIP["chip (fast bursts)"]
```

## The PDN impedance target

We design the PDN as an **impedance** seen by the chip across frequency, and aim
to keep it below a **target impedance**:

$$Z_{target} = \frac{\Delta V_{allowed}}{\Delta I_{max}}.$$

A real capacitor is not ideal - it has series inductance (**ESL**) and resistance
(**ESR**), so it is a **series RLC** that resonates at

$$f_{res} = \frac{1}{2\pi\sqrt{L_{ESL}\,C}}.$$

Below resonance it looks capacitive, above it looks inductive - so each cap value
only helps in a band. Slide the capacitance and watch the impedance notch move:

```plot
{"title": "Decoupling cap impedance |Z| vs frequency (slide C)", "xLabel": "frequency (MHz)", "yLabel": "|Z| (ohm)", "xRange": [1, 200], "yRange": [0, 4], "grid": true, "controls": [{"name": "C", "range": [10, 200], "value": 100, "label": "capacitance C (nF)"}], "functions": [{"expr": "sqrt(0.02^2 + (159000/(C*x) - 0.001*x*6.283)^2)", "label": "|Z| of one cap"}]}
```

This is why boards use **many cap values in parallel** (e.g. 100 nF + 1 uF +
10 uF + a bulk electrolytic): each covers a different frequency band, and together
they hold $|Z|$ below target from kHz to hundreds of MHz.

```matlab
dV = 0.05; dI = 5;                 % allow 50 mV droop at 5 A step
Ztarget = dV/dI;                   % 0.01 ohm target impedance
C = 100e-9; ESL = 1e-9;
fres = 1/(2*pi*sqrt(ESL*C));       % cap self-resonant frequency
```

```python
import numpy as np
dV, dI = 0.05, 5                   # 50 mV droop at 5 A step
Ztarget = dV/dI                    # 0.01 ohm
C, ESL = 100e-9, 1e-9
fres = 1/(2*np.pi*np.sqrt(ESL*C))  # self-resonant frequency
```

> **Practical insight:** the **mounting inductance** (the loop from pad through
> via to plane) usually dominates ESL. A small 0402 cap with short, fat vias right
> at the pin beats a big cap 10 mm away.

**Next:** where that current goes back - grounding and return paths.
