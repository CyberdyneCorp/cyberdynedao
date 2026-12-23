# Microwave materials & components: connectors, dB & couplers

Microwave systems are built from a kit of standard parts joined by standard
connectors and described in a standard unit - the **decibel**. Get fluent in
these and datasheets stop being intimidating.

## The decibel: why everything is in dB

RF spans enormous dynamic ranges (a receiver may handle signals a trillion times
weaker than the transmitter), so we use a **logarithmic** scale:

$$P_{dB} = 10\log_{10}\frac{P}{P_{ref}}, \qquad
V_{dB} = 20\log_{10}\frac{V}{V_{ref}}.$$

Gains **add** and losses **subtract** instead of multiplying. Handy anchors:
3 dB = x2 power, 10 dB = x10, 20 dB = x100. **dBm** references 1 milliwatt, so
0 dBm = 1 mW and +30 dBm = 1 W. Notice how a linear power ratio maps to a gentle
log curve:

```plot
{"title": "The decibel scale: 10 log10(power ratio)", "xLabel": "power ratio (linear)", "yLabel": "dB", "xRange": [0.1, 100], "yRange": [-10, 20], "grid": true, "functions": [{"expr": "10*log10(x)", "label": "10 log10(ratio)", "color": "#2563eb"}]}
```

## Connectors and cables

| Connector | Typical use | Notes |
|-----------|-------------|-------|
| **SMA** | up to ~18 GHz | the lab workhorse, 50 ohm |
| **N-type** | up to ~11 GHz | rugged, higher power |
| **BNC** | < 1 GHz | quick-connect, instrumentation |
| **2.92/2.4 mm** | up to 40+ GHz | precision metrology |

Mismatched or worn connectors add reflection and loss - a major source of
measurement error.

## Attenuators, terminations and the directional coupler

- **Attenuator**: a resistive pad that drops power by a fixed dB while staying
  matched (protects inputs, sets levels).
- **Termination (load)**: a 50 ohm "dummy load" that absorbs a wave with no
  reflection.
- **Directional coupler**: samples a known fraction of the **forward** wave (and
  separately the reverse) - the heart of power monitoring and VSWR meters.

```mermaid
flowchart LR
  IN["input"] --> THRU["through (most power)"]
  IN --> CPL["coupled port (-20 dB sample)"]
  THRU --> OUT["output"]
```

A coupler's key specs are **coupling** (how much is tapped), **directivity** (how
well it separates forward from reverse), and **insertion loss**.

## Real applications

- A **power meter** taps the line through a directional coupler so it reads
  forward power without interrupting the signal.
- **Reflectometers / VSWR meters** compare coupled forward and reverse waves.
- **dB math** is how every link budget (next course) is computed.

```matlab
P_mW = 100;
P_dBm = 10*log10(P_mW);            % 20 dBm
gain = 30; loss = 6;               % dB
P_out_dBm = P_dBm + gain - loss;   % chain in dB: just add and subtract
```

```python
import numpy as np
P_mW = 100
P_dBm = 10*np.log10(P_mW)          # 20 dBm
gain, loss = 30, 6                 # dB
P_out_dBm = P_dBm + gain - loss    # add gains, subtract losses
```

> **Practical insight:** once you think in dB and dBm, an entire RF chain is just
> addition and subtraction - amplifier gains plus, cable and connector losses
> minus. That is the whole point of the unit.

**Next:** put it together - compute and plot reflection and VSWR yourself.
