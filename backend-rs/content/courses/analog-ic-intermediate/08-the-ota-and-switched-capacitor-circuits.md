# The OTA and switched-capacitor circuits

On-chip you rarely have precise resistors - but you have excellent **capacitors**
and fast **switches**. **Switched-capacitor** (SC) circuits exploit this, and the
amplifier that drives them is the **OTA**.

## The OTA: a transconductor, not a voltage amplifier

An **Operational Transconductance Amplifier** outputs a **current** proportional
to its differential input voltage, $i_{out} = g_m\,v_{id}$. Unlike an op-amp it is
**not** meant to drive resistive loads - it drives **capacitors**, which is
exactly what SC and continuous-time filters present. That makes it the standard
gain element inside ICs.

## A switched capacitor *is* a resistor

Toggle a capacitor between two nodes at frequency $f_s$ and it ferries a packet of
charge $C\,\Delta V$ each cycle. The average current makes it behave like a
resistor:

$$R_{eq} = \frac{1}{C f_s}.$$

This is the key idea: a switch + capacitor **emulates a resistor whose value is
set by a clock**. Slide the clock frequency and watch the equivalent resistance:

```plot
{"title": "Switched-cap equivalent resistance Req = 1/(C fs), C=1pF (slide C)", "xLabel": "clock frequency fs (MHz)", "yLabel": "equivalent resistance (Mohm)", "xRange": [1, 50], "yRange": [0, 12], "grid": true, "controls": [{"name": "Cpf", "range": [1, 5], "value": 1, "label": "capacitor C (pF)"}], "functions": [{"expr": "1/(Cpf*x)*1000", "label": "Req"}]}
```

## gm/C filters and SC integrators

- A **gm/C filter** sets a pole at $g_m/C$ using only an OTA and a capacitor -
  tunable by the bias current, ideal for on-chip continuous-time filtering.
- A **SC integrator** replaces the resistor of an op-amp integrator with a
  switched cap, so its time constant becomes a **ratio of capacitors times a
  clock** - $C_1/(C_2 f_s)$. Capacitor *ratios* match to ~0.1% on silicon, while
  absolute values vary wildly, so SC circuits are remarkably **precise** and
  process-independent.

## Sampling: where it meets the digital world

A switch and a capacitor form a **sample-and-hold**: close the switch to track the
input, open it to freeze the value. This is the literal front end of the data
converters in the Advanced course - and SC integrators are the heart of the
delta-sigma modulator there.

```mermaid
flowchart LR
  VIN["Vin"] --> SW1["phase-1 switch"]
  SW1 --> CAP["sampling cap C"]
  CAP --> SW2["phase-2 switch"]
  SW2 --> OTA["OTA integrator"]
  OTA --> OUT["sampled / integrated output"]
```

```spice
* SC integrator: C1 sampled onto C2 around an OTA, two-phase clock phi1/phi2
.subckt sc_int in out
S1 in x phi1 0 sw
S2 x 0 phi2 0 sw
C1 x 0 1p
E1 out 0 0 x 1000
C2 out x 2p
.ends
```

```python
C, fs = 1e-12, 10e6
Req = 1 / (C * fs)                  # switched-cap equivalent resistor (ohm)
gm = 1e-3
f_pole = gm / (2 * 3.14159 * 2e-12) # gm/C filter pole (Hz)
C1, C2 = 1e-12, 2e-12
sc_gain = C1 / C2                   # SC gain set by a capacitor ratio
print(Req, f_pole, sc_gain)
```

**Real-world:** SC circuits build the precise filters in audio codecs, the gain
stages in pipeline and delta-sigma ADCs, and the anti-alias/decimation filters in
nearly every modern mixed-signal chip. Their accuracy rests entirely on capacitor
ratio matching - a uniquely IC-friendly property.

**Next:** put feedback theory to work - plot loop gain, phase margin, and a
bandgap curve.
