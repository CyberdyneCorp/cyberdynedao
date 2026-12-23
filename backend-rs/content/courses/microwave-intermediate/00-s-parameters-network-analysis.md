# S-parameters & network analysis

At microwave frequencies you cannot easily measure voltage and current (probes
load the circuit and standing waves make "the" voltage ambiguous). Instead we
describe a device by how it **scatters waves**: the **scattering parameters**, or
**S-parameters**.

## The S-matrix

For a two-port (input port 1, output port 2), incident waves $a_1, a_2$ produce
reflected waves $b_1, b_2$:

$$\begin{bmatrix} b_1 \\ b_2 \end{bmatrix} =
\begin{bmatrix} S_{11} & S_{12} \\ S_{21} & S_{22} \end{bmatrix}
\begin{bmatrix} a_1 \\ a_2 \end{bmatrix}.$$

Each parameter has a plain-English meaning (measured with the other port
terminated in $Z_0$):

| Parameter | Meaning |
|-----------|---------|
| $S_{11}$ | input **reflection** (how badly the input is matched) |
| $S_{21}$ | **forward transmission** (gain or loss through the device) |
| $S_{12}$ | reverse transmission (isolation / leakage backward) |
| $S_{22}$ | output reflection |

## Return loss and insertion loss

Two everyday numbers fall straight out of the S-parameters, both in dB:

$$\text{return loss} = -20\log_{10}|S_{11}|, \qquad
\text{insertion loss} = -20\log_{10}|S_{21}|.$$

A filter's $|S_{21}|$ vs frequency *is* its response. Here is a band-pass
$|S_{21}|$ whose center and width you can slide:

```plot
{"title": "Band-pass |S21| in dB (slide center and Q)", "xLabel": "frequency (GHz)", "yLabel": "|S21| (dB)", "xRange": [1, 5], "yRange": [-40, 2], "grid": true, "controls": [{"name": "f0", "range": [2, 4], "value": 3, "label": "center f0 (GHz)"}, {"name": "Q", "range": [3, 20], "value": 8, "label": "selectivity Q"}], "functions": [{"expr": "-10*log10(1 + Q*Q*(x/f0 - f0/x)*(x/f0 - f0/x))", "label": "|S21| (dB)"}]}
```

## The VNA and two-ports

The **vector network analyzer (VNA)** is the instrument that measures
S-parameters: it sends a known wave into each port and measures the magnitude and
phase of what comes back and through. After a **calibration** (SOLT: short, open,
load, thru) that removes cable and connector errors, it reports the device's true
S-matrix - usually displayed on a Smith chart ($S_{11}$) and a log-magnitude plot
($S_{21}$).

```mermaid
flowchart LR
  VNA["VNA port 1"] -->|a1| DUT["device under test"]
  DUT -->|b1 reflected| VNA
  DUT -->|b2 transmitted| VNA2["VNA port 2"]
```

## Real applications

- **Characterizing a filter, amplifier, or antenna** before it goes into a system.
- **Cascading** blocks: convert S to **T (ABCD)** parameters, multiply, convert
  back - that is how a whole chain's response is predicted.

```matlab
S11 = 0.1; S21 = 0.95;
return_loss    = -20*log10(abs(S11));   % ~20 dB (good match)
insertion_loss = -20*log10(abs(S21));   % ~0.4 dB
```

```python
import numpy as np
S11, S21 = 0.1, 0.95
return_loss = -20*np.log10(abs(S11))    # ~20 dB
insertion_loss = -20*np.log10(abs(S21)) # ~0.4 dB
```

> **Practical insight:** S-parameters are the universal trade language of RF.
> Vendors ship `.s2p` Touchstone files; tools like scikit-rf in Python read,
> cascade, and de-embed them programmatically.

**Next:** the passive building blocks - couplers, dividers, circulators, filters.
