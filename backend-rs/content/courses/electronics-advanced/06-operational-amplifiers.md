# Operational amplifiers

The **operational amplifier** is a differential amplifier with enormous gain
($10^5$ or more) that you tame with **feedback** into precise, predictable
circuits. Analyse almost any op-amp circuit with two **ideal-op-amp rules**:

1. **No current flows into the inputs** (infinite input impedance).
2. With negative feedback, the op-amp drives its output so the **two inputs are
   equal** ($V_+ = V_-$) - the "virtual short".

## The two canonical amplifiers

**Non-inverting** (gain $\ge 1$, high input impedance):

$$V_{out} = V_{in}\left(1 + \frac{R_f}{R_{in}}\right).$$

```plot
{"title": "Non-inverting amplifier gain = 1 + Rf/Rin (slide Rin)", "xLabel": "Rf (kohm)", "yLabel": "gain (V/V)", "xRange": [0, 100], "yRange": [0, 110], "grid": true, "controls": [{"name": "Rin", "range": [1, 20], "value": 10, "label": "Rin (kohm)"}], "functions": [{"expr": "1 + x/Rin", "label": "gain"}]}
```

**Inverting** (gain can be < 1, sets a virtual ground at $V_-$):

$$V_{out} = -V_{in}\,\frac{R_f}{R_{in}}.$$

```mermaid
flowchart LR
  VIN["Vin"] --> RIN["Rin"] --> N(("V- (virtual gnd)"))
  N --> OA["op-amp"]
  OA --> VOUT["Vout"]
  VOUT --> RF["Rf"] --> N
```

## Beyond gain

Swap resistors for capacitors and the op-amp becomes an **integrator** or
**differentiator**; add an RC network in the feedback and you get **active
filters** (next lesson). Other staples: the **comparator**, **summing
amplifier**, **difference/instrumentation amplifier** (for tiny sensor signals),
and the **buffer** (gain 1, isolates a high-impedance source from a load).

```matlab
Rin = 10e3; Rf = 100e3;
gain_inv    = -Rf/Rin;            % -10
gain_noninv = 1 + Rf/Rin;         % +11
```

```python
Rin, Rf = 10e3, 100e3
gain_inv = -Rf/Rin                # -10
gain_noninv = 1 + Rf/Rin          # +11
```

> **Practical insight:** real op-amps aren't ideal - finite **gain-bandwidth
> product**, input **offset voltage**, **slew rate**, and bias currents all bite.
> The gain-bandwidth product means a 1 MHz op-amp at gain 100 only reaches
> ~10 kHz: bandwidth = GBW / gain.

**Next:** building active filters and analog blocks.
