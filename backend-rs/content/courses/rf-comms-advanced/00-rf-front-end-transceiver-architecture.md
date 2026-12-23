# RF front-end & transceiver architecture

A radio's **front-end** is the chain of analog blocks between the antenna and the
digital signal processor. Its job: take a femtowatt signal buried in noise and
deliver clean baseband bits - or the reverse on transmit.

```mermaid
flowchart LR
  ANT["antenna"] --> LNA["LNA: low-noise amplify"]
  LNA --> MIX["mixer: shift frequency"]
  LO["local oscillator"] --> MIX
  MIX --> IF["IF filter + amplify"]
  IF --> ADC["ADC -> DSP"]
```

## The key building blocks

- **LNA (low-noise amplifier):** the *first* stage. By Friis' formula it sets the
  whole receiver's noise figure, so it must add almost no noise of its own.
- **Mixer:** multiplies the signal by a **local oscillator (LO)**, shifting it to
  a new frequency. Multiplying two sinusoids creates sum and difference
  frequencies - the **heterodyne** principle.
- **Filters:** select the wanted band and reject images and out-of-band junk.
- **PA (power amplifier):** on transmit, boosts the signal to watts. Its
  efficiency and linearity dominate a phone's battery and signal quality.

## Mixing: the heart of frequency conversion

Multiply $\cos(2\pi f_{RF} t)$ by $\cos(2\pi f_{LO} t)$ and you get components at
$f_{RF} \pm f_{LO}$:

$$\cos(A)\cos(B) = \tfrac{1}{2}\cos(A-B) + \tfrac{1}{2}\cos(A+B).$$

Slide the LO frequency to see the difference (downconverted) tone move:

```plot
{"title": "Mixer output: product of RF and LO makes sum + difference tones (slide LO)", "xLabel": "time", "yLabel": "amplitude", "xRange": [0, 1], "yRange": [-1.2, 1.2], "grid": true, "controls": [{"name": "flo", "range": [6, 14], "value": 8, "label": "LO frequency"}], "functions": [{"expr": "0.5*cos(2*pi*(10-flo)*x) + 0.5*cos(2*pi*(10+flo)*x)", "label": "mixer output (RF=10)"}]}
```

## Superheterodyne vs direct conversion

- **Superheterodyne** (Armstrong, 1918): mix down to a fixed **intermediate
  frequency (IF)** where high-quality, fixed filters and amplifiers do the work.
  Dominated radio for a century. Its weakness: the **image frequency**, a second
  band $2 f_{IF}$ away that also lands on the IF and must be filtered out first.
- **Direct conversion (zero-IF):** mix straight to baseband ($f_{IF} = 0$). No
  image problem and highly integrable - but suffers DC offset and LO leakage.
  Dominates modern integrated transceivers.

## I/Q: the universal representation

Modern radios split the signal into **in-phase (I)** and **quadrature (Q)** paths
- mixing by $\cos$ and $\sin$. Any modulation (AM, FM, QAM, OFDM) is just a
trajectory in the I/Q plane, generated and recovered in DSP. This is what makes
**software-defined radio** possible.

```matlab
fRF = 1e9; fLO = 0.99e9; t = 0:1e-11:1e-7;
rf  = cos(2*pi*fRF*t);
lo  = cos(2*pi*fLO*t);
ifsig = rf.*lo;                    % mixer: yields 10 MHz + 1.99 GHz
```

```python
import numpy as np
fRF, fLO = 1e9, 0.99e9
t = np.arange(0, 1e-7, 1e-11)
rf = np.cos(2*np.pi*fRF*t)
lo = np.cos(2*np.pi*fLO*t)
ifsig = rf*lo                      # 10 MHz IF + 1.99 GHz sum
```

> **Practical insight:** the front-end's noise figure and linearity (IP3,
> spurious-free dynamic range) set what the whole radio can hear. A great DSP
> behind a poor LNA is wasted.

**Next:** how much signal actually arrives - the link budget.
