# Microwave components: couplers, Wilkinson divider, circulators & filters

A microwave system is assembled from a handful of passive blocks, each defined by
its S-matrix. Knowing what each does (and its limits) lets you read a block
diagram fluently.

## Power dividers and the Wilkinson

A **power divider** splits one input into two outputs. The **Wilkinson power
divider** is the favorite: two quarter-wave lines plus an **isolation resistor**
give an equal, in-phase 3 dB split that is matched at all ports **and** isolates
the two outputs from each other - so a reflection off one output does not couple
into the other. The lines are $\sqrt{2}\,Z_0 \approx 70.7$ ohm for a 50 ohm
system.

## Directional couplers and hybrids

A **directional coupler** taps a fixed fraction of the forward wave. The **90
degree hybrid** (branch-line) and **180 degree hybrid (rat-race)** split power
with a defined phase difference - the workhorses of balanced amplifiers and
mixers.

## Circulators and isolators

A **circulator** is a non-reciprocal three-port (using a magnetized ferrite):
power entering port 1 leaves only at port 2, port 2 to port 3, port 3 to port 1.
Terminate one port and it becomes an **isolator** that passes the forward wave but
absorbs the reflected one - protecting a transmitter's power amplifier from a bad
antenna match. It also lets a radar share one antenna for transmit and receive.

```mermaid
flowchart LR
  P1["port 1 (TX)"] --> P2["port 2 (antenna)"]
  P2 --> P3["port 3 (RX)"]
  P3 --> P1
```

## Filters

A **filter** passes one band and rejects others. Key specs are **center
frequency**, **bandwidth**, **insertion loss** in-band, and **rejection** out of
band. Slide the order and watch the skirts get steeper:

```plot
{"title": "Low-pass filter rolloff steepens with order (slide order n)", "xLabel": "frequency / cutoff", "yLabel": "|H| (dB)", "xRange": [0.2, 5], "yRange": [-60, 3], "grid": true, "controls": [{"name": "n", "range": [1, 6], "value": 3, "label": "filter order n"}], "functions": [{"expr": "-10*log10(1 + x^(2*n))", "label": "Butterworth |H| (dB)"}]}
```

Implementations: **lumped LC** at lower frequencies, **coupled microstrip lines**
on a PCB, and high-Q **cavity/waveguide filters** in base stations and radar.

## Real applications

- A **Wilkinson** feeds two antennas equally from one transmitter.
- An **isolator** protects a 100 W base-station amplifier from antenna mismatch.
- **Duplexer filters** let a phone transmit and receive on nearby frequencies
  through one antenna.

```matlab
Z0 = 50;
Z_wilkinson = sqrt(2)*Z0;          % 70.7 ohm quarter-wave arms
R_iso = 2*Z0;                      % 100 ohm isolation resistor
coupling_dB = 20;                  % a 20 dB coupler taps 1% of the power
```

```python
import numpy as np
Z0 = 50
Z_wilkinson = np.sqrt(2)*Z0        # 70.7 ohm arms
R_iso = 2*Z0                       # 100 ohm isolation resistor
coupling_dB = 20                   # taps 1% of forward power
```

> **Practical insight:** circulators/isolators are **non-reciprocal** - they break
> the usual "what goes forward can go back" symmetry, which is exactly why they
> protect amplifiers and enable single-antenna radar.

**Next:** launching energy into space - antenna fundamentals.
