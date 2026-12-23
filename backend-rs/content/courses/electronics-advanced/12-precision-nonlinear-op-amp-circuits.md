# Precision & nonlinear op-amp circuits

Put a **nonlinear element** (a diode or transistor) *inside* the feedback loop
and the op-amp's gain **corrects for its imperfections** - giving precise
nonlinear functions you could never get from the device alone.

## Precision (active) rectifier - the "superdiode"

An ordinary diode rectifier has a dead zone: nothing happens until the input
clears the ~0.7 V drop, useless for small signals. Wrap the diode in an op-amp's
feedback and the loop drives the op-amp output ~0.7 V *higher* to compensate -
so the **rectified output has no dead zone**:

```plot
{"title": "Precision rectifier removes the diode's 0.7 V dead zone", "xLabel": "input voltage (V)", "yLabel": "rectified output (V)", "xRange": [-2, 2], "yRange": [-0.2, 2], "grid": true, "functions": [{"expr": "max(0, x)", "label": "precision rectifier (ideal)", "color": "#16a34a"}, {"expr": "max(0, x - 0.7)", "label": "plain diode (dead zone)", "color": "#dc2626"}]}
```

It rectifies millivolt signals - essential in AC meters, peak/RMS detectors, and
sensor front-ends.

## Log & antilog amplifiers

A diode or BJT's exponential $I$-$V$ in the feedback path makes the **output
proportional to the logarithm of the input** (and antilog with it in the input
path):

$$V_{out} \approx -V_T \ln\!\left(\frac{V_{in}}{I_s R}\right).$$

```plot
{"title": "Log amplifier compresses a wide input range", "xLabel": "input voltage (V)", "yLabel": "output (V)", "xRange": [0.02, 5], "yRange": [-1.5, 2.2], "grid": true, "functions": [{"expr": "-0.5*ln(x/1)", "label": "Vout ~ -k ln(Vin)"}]}
```

Why care? **Logs turn multiplication into addition**: log both signals, add,
antilog - that's an **analog multiplier/divider**, and the basis of dB meters,
audio compressors (companding), and old analog computers.

## The rest of the nonlinear toolkit

| Circuit | Nonlinear element | Does |
|---------|-------------------|------|
| Precision rectifier | diode in feedback | rectify small signals |
| Log / antilog amp | diode/BJT in feedback | compress / expand, multiply |
| **Peak detector** | diode + hold capacitor | capture and hold the maximum |
| **Sample-and-hold** | switch + capacitor + buffer | freeze a value (front of every ADC) |
| **Clipper / limiter** | diodes (often Zener) | bound the output swing |

```mermaid
flowchart LR
  VIN["Vin"] --> OA["op-amp"]
  OA --> D["diode (in feedback)"]
  D --> VOUT(("Vout"))
  VOUT --> OA
```

```matlab
Vt = 0.026; Is = 1e-12; R = 10e3;
Vout = -Vt * log(Vin/(Is*R));     % log amplifier
```

```python
import numpy as np
Vt, Is, R = 0.026, 1e-12, 10e3
Vout = -Vt * np.log(Vin/(Is*R))   # log amplifier
```

> **Practical insight:** feedback "hides" a diode's 0.7 V or a BJT's spread, but
> it can't beat the op-amp's **slew rate and recovery time** - precision
> nonlinear circuits are bandwidth-limited. Many modern designs sample early and
> do the nonlinearity in DSP, but precision analog front-ends still rely on these.

**Next:** generating waveforms from scratch - oscillators.
