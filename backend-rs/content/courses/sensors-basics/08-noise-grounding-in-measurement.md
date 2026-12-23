# Noise & grounding in measurement

The fastest way to ruin a good sensor is sloppy wiring. **Noise** and **ground
problems** can be larger than the signal you're trying to measure, and they are
the number-one cause of mysterious, irreproducible readings on the bench.

## Where noise comes from

- **Thermal (Johnson) noise** - fundamental, from any resistor; floor rises with
  resistance, bandwidth, and temperature: $v_n = \sqrt{4 k_B T R\,\Delta f}$.
- **Interference** - 50/60 Hz mains hum, switching-supply spikes, radio. This is
  *coupled* in and can be fought with shielding and layout.
- **Quantization noise** - from the ADC itself (Intermediate course).

A noisy measurement is the clean signal plus an unwanted component. The more
bandwidth you let through, the more noise you collect - so a conditioning
low-pass filter both shapes the signal and **limits the noise**.

```plot
{"title": "Signal plus interference: a clean sine corrupted by 60 Hz hum", "xLabel": "time (ms)", "yLabel": "voltage", "xRange": [0, 40], "yRange": [-2.2, 2.2], "grid": true, "functions": [{"expr": "sin(2*pi*x/40)", "label": "clean signal", "color": "#16a34a"}, {"expr": "sin(2*pi*x/40) + 0.6*sin(2*pi*60*x/1000)", "label": "with 60 Hz hum", "color": "#dc2626"}]}
```

## Differential measurement and guarding

The single best defence is to measure **differentially**: read the *difference*
between two wires routed together. Interference couples almost equally into both
(it is **common-mode**), so the difference cancels it. An **instrumentation
amplifier**'s ability to do this is its **common-mode rejection ratio** (CMRR) -
the higher the better. A higher CMRR crushes the common-mode hum harder:

```plot
{"title": "Common-mode rejection: residual hum vs CMRR (slide CMRR in dB)", "xLabel": "common-mode hum amplitude (V)", "yLabel": "residual at output (mV)", "xRange": [0, 5], "yRange": [0, 60], "grid": true, "controls": [{"name": "cmrr", "range": [40, 100], "value": 60, "label": "CMRR (dB)"}], "functions": [{"expr": "1000*x/pow(10, cmrr/20)", "label": "residual hum"}]}
```

## Grounding: the silent killer

- **Ground loops** - when two points you assumed were "ground" sit at slightly
  different potentials, a current flows through the shared ground and adds a noise
  voltage to your signal. Cure: a **single-point (star) ground**.
- **Shielding** - a grounded shield around the cable intercepts capacitively
  coupled interference. Ground the shield at **one end only** to avoid a loop.
- **Guarding** - drive a guard trace at the signal's own potential to stop
  leakage currents in high-impedance measurements.

```mermaid
flowchart TB
  SIG["sensor signal"] --> SH["shielded cable"]
  SH --> INST["instrumentation amp (differential)"]
  GND["star ground (single point)"] --> INST
  SH -.shield grounded one end.-> GND
```

```matlab
kB = 1.380649e-23; T = 300; R = 1e6; BW = 1e4;
vn = sqrt(4*kB*T*R*BW);           % thermal noise voltage (Vrms)
cmrr_dB = 90;  rejection = 10^(cmrr_dB/20);  % 90 dB -> 31623x
```

```python
import numpy as np
kB, T, R, BW = 1.380649e-23, 300, 1e6, 1e4
vn = np.sqrt(4*kB*T*R*BW)         # thermal noise (Vrms)
cmrr_dB = 90; rejection = 10**(cmrr_dB/20)  # 90 dB
```

> **Practical insight:** when a reading is noisy, suspect the **wiring** before
> the sensor. Twist signal pairs, shield, measure differentially, and ground at a
> single point - most "bad sensors" are actually bad grounds.

**Next:** put it together - simulate a bridge and linearize a sensor.
