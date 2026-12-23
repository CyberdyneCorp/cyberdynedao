# The Smith chart & impedance matching

Before computers, RF engineers solved transmission-line problems graphically on
the **Smith chart** - and it is still the universal language of RF, drawn live by
every network analyzer.

## What the chart is

The Smith chart maps the entire right-half impedance plane onto the **unit disk**
of the reflection coefficient $\Gamma$. Constant-resistance and
constant-reactance lines become circles and arcs. The center is a perfect match
($\Gamma = 0$, $Z = Z_0$); the rim is total reflection ($|\Gamma| = 1$).

The reflection coefficient's magnitude is a **circle** of constant radius;
moving along a lossless line just rotates you around it. Here is the
$|\Gamma| = $ const locus you would trace (slide the magnitude):

```plot
{"title": "Smith chart: constant-|gamma| circle in the reflection plane", "xLabel": "Re(gamma)", "yLabel": "Im(gamma)", "xRange": [-1.1, 1.1], "yRange": [-1.1, 1.1], "grid": true, "controls": [{"name": "g", "range": [0.1, 1], "value": 0.5, "label": "|gamma|"}], "parametric": [{"x": "g*cos(t)", "y": "g*sin(t)", "range": [0, 6.2832], "label": "constant |gamma|"}]}
```

## Why match?

A mismatch wastes power (reflected), distorts signals (standing waves), and can
damage transmitters. **Matching** inserts a lossless network that transforms
$Z_L$ to $Z_0$ at the design frequency.

## Matching techniques

| Technique | Idea | Best for |
|-----------|------|----------|
| **L-network** | two reactances (a series + a shunt) | narrowband, lumped |
| **Stub** | a shorted/open line length in shunt | distributed, microwave |
| **Quarter-wave** | a $\lambda/4$ line of $Z = \sqrt{Z_0 Z_L}$ | matching two real impedances |

The **quarter-wave transformer** is elegant: a line one quarter-wavelength long
inverts impedance, so a section of $Z = \sqrt{Z_0 Z_L}$ matches a real load to
the line. Its match is perfect only at the design frequency and degrades as you
move away - slide the load to see the needed transformer impedance:

```plot
{"title": "Quarter-wave transformer impedance Z = sqrt(Z0 ZL) (slide Z0)", "xLabel": "load ZL (ohm)", "yLabel": "transformer Z (ohm)", "xRange": [10, 200], "yRange": [0, 150], "grid": true, "controls": [{"name": "Z0", "range": [25, 100], "value": 50, "label": "line Z0 (ohm)"}], "functions": [{"expr": "sqrt(Z0*x)", "label": "Z_quarter-wave"}]}
```

```mermaid
flowchart LR
  SRC["source Z0"] --> QW["quarter-wave line sqrt(Z0 ZL)"] --> LOAD["load ZL"]
```

## Where this shows up

Every **antenna tuner**, **amplifier** input/output network, **filter** design,
and **RFID** tag is a matching problem. Modern software (Keysight ADS, scikit-rf
in Python) does it numerically, but the Smith chart is still how engineers
*think* about it.

```matlab
Z0 = 50; ZL = 100;
Zqw = sqrt(Z0*ZL);        % quarter-wave transformer -> ~70.7 ohm
```

```python
import numpy as np
Z0, ZL = 50, 100
Zqw = np.sqrt(Z0*ZL)      # ~70.7 ohm
```

**Next:** launching the wave into free space - antennas.
