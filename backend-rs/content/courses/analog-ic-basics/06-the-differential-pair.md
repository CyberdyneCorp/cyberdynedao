# The differential pair

The **differential pair** is the input of nearly every op-amp, comparator, and
high-speed link. Two matched transistors share a **tail current source**; you
drive their gates with a differential signal and steer the tail current between
the two branches.

## Steering the tail current

For a tail current $I_{SS}$, the two drain currents depend on the differential
input $v_{id} = v_{g1} - v_{g2}$. For small signals it is **linear**; for large
signals the pair **saturates**, dumping all the tail into one side. That smooth
tanh-like steering curve (slide the tail current):

```plot
{"title": "Diff-pair current steering: I1 - I2 vs differential input (slide Iss)", "xLabel": "differential input vid (V)", "yLabel": "output current (uA)", "xRange": [-0.4, 0.4], "yRange": [-220, 220], "grid": true, "controls": [{"name": "Iss", "range": [50, 200], "value": 100, "label": "tail current Iss (uA)"}], "functions": [{"expr": "Iss*tanh(8*x)", "label": "I1 - I2"}]}
```

## Common-mode rejection: the superpower

A differential pair amplifies the **difference** of its inputs and ignores what
they have in **common**. Shift both inputs up by the same amount and the tail
current splits the same way - the output barely moves. The **common-mode
rejection ratio** (CMRR) measures this:

$$\text{CMRR} = \frac{A_{dm}}{A_{cm}}, \qquad A_{cm} \approx \frac{-g_m R_D}{1 + 2 g_m R_{tail}}.$$

A better (higher $r_o$) tail current source means a larger $R_{tail}$, smaller
$A_{cm}$, and higher CMRR - which is why the tail is usually a cascode mirror.
This is how an instrumentation front-end pulls a millivolt sensor signal off a
noisy common-mode background.

## The active load: free single-ended gain

Loading the pair with two resistors wastes gain and headroom. Replace them with a
**current-mirror active load** and you get two wins: it converts the differential
signal to a **single-ended** output, and it doubles the effective output current,
giving a single-stage gain of

$$A_{dm} = g_m (r_{o,n} \parallel r_{o,p}).$$

```mermaid
flowchart TB
  IN1["v+ -> M1"] --> NODE1["drain 1"]
  IN2["v- -> M2"] --> NODE2["drain 2 (output)"]
  NODE1 --> ML["mirror load (PMOS)"]
  NODE2 --> ML
  TAIL["tail current source Iss"] --> M1M2["shared source"]
```

```spice
* NMOS differential pair with PMOS mirror load
M1 op inp tail 0 nmos W=20u L=0.5u
M2 on inn tail 0 nmos W=20u L=0.5u
M3 op op vdd vdd pmos W=40u L=0.5u
M4 on op vdd vdd pmos W=40u L=0.5u
Itail tail 0 100u
Vdd vdd 0 1.8
.model nmos NMOS (VTO=0.6 KP=120u LAMBDA=0.1)
.model pmos PMOS (VTO=-0.6 KP=40u LAMBDA=0.12)
.op
```

```python
gm, ro_n, ro_p = 1e-3, 80e3, 100e3
Adm = gm * (ro_n * ro_p) / (ro_n + ro_p)   # single-stage diff gain
Rtail = 2e6                                # cascode tail -> high CMRR
Acm = -gm * 50e3 / (1 + 2 * gm * Rtail)    # tiny common-mode gain
print(Adm, Acm)
```

**Real-world:** the diff pair is the literal front door of the LM741, every CMOS
op-amp, ECG/biopotential amplifiers, and the receivers in USB, PCIe, and Ethernet
(where CMRR rejects the noise picked up equally on both wires).

**Next:** what limits how fast all of this can go - frequency response.
