# Bandgap and voltage references

Every data converter and regulator needs a **stable reference** that does not
drift with temperature or supply. The **bandgap reference** is the elegant trick
that delivers ~1.2 V almost independent of temperature.

## PTAT and CTAT: two opposite slopes

The secret is combining two quantities with opposite temperature coefficients:

- **CTAT** (Complementary To Absolute Temperature): a diode/BJT base-emitter
  voltage $V_{BE}$ **falls** with temperature (~-2 mV/C).
- **PTAT** (Proportional To Absolute Temperature): the **difference** of two
  $V_{BE}$ at different current densities **rises** with temperature,
  $\Delta V_{BE} = \frac{kT}{q}\ln N$.

Add a scaled PTAT term to a CTAT term and the slopes **cancel**:

$$V_{ref} = V_{BE} + M\,\Delta V_{BE} \approx 1.2\,\text{V (flat over temperature)}.$$

Slide the PTAT multiplier $M$ and watch the temperature curve tilt from falling
(too little PTAT) through flat to rising (too much):

```plot
{"title": "Bandgap = CTAT + M*PTAT vs temperature (slide M to flatten)", "xLabel": "temperature (deg C)", "yLabel": "Vref (V)", "xRange": [-40, 125], "yRange": [1.15, 1.30], "grid": true, "controls": [{"name": "M", "range": [5, 12], "value": 8, "label": "PTAT multiplier M"}], "functions": [{"expr": "1.25 - 0.002*x + M*0.00025*(x + 273)", "label": "Vref(T)"}]}
```

The flattest curve (the right $M$) is a gentle parabola - the residual
**curvature** is what limits a simple bandgap to tens of ppm/C; curvature-
corrected designs do better.

## PSRR: ignoring the supply

A reference must also reject **supply** ripple - quantified by the **power-supply
rejection ratio** (PSRR). The reference is biased by current mirrors and often
cascoded specifically to keep supply wiggle out of $V_{ref}$, because that ripple
would otherwise show up directly in an ADC's output.

```mermaid
flowchart LR
  VBE["VBE (CTAT, -2mV/C)"] --> SUM["sum"]
  DVBE["delta-VBE (PTAT, +k/q ln N)"] --> GAIN["x M"]
  GAIN --> SUM
  SUM --> VREF["Vref ~ 1.2 V, flat over T"]
```

```spice
* Bandgap core: two BJTs at ratio N, op-amp forces equal node voltages
Q1 n1 b 0 npn 1
Q2 n2 b 0 npn 8
R1 vref n1 10k
R2 vref n2 10k
R3 n2 nx 1k
.model npn NPN
.op
```

```python
import math

k, q = 1.380649e-23, 1.602e-19
T = 300.0
N = 8                               # emitter-area ratio
dVbe = (k * T / q) * math.log(N)    # PTAT term (~54 mV at 300 K)
Vbe = 0.65                          # CTAT term
M = 8.0                             # PTAT multiplier to cancel slopes
Vref = Vbe + M * dVbe               # ~1.2 V
print(dVbe * 1e3, "mV", Vref, "V")
```

**Real-world:** a bandgap sits in essentially every mixed-signal chip - it sets
the full-scale of every ADC and DAC, the output of every voltage regulator, and
the trip point of every power-on reset. Its temperature drift directly limits
system accuracy.

**Next:** the analog blocks that talk to sampled-data systems - OTAs and
switched-capacitor circuits.
