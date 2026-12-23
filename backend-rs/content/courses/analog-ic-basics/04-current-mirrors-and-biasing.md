# Current mirrors and biasing

Amplifiers need stable **bias currents**, and on a chip you cannot use precise
resistors. The trick: make **one** good reference current, then copy it
everywhere with a **current mirror**.

## The basic mirror

Two matched transistors share a gate-source voltage. If they see the same
$V_{GS}$ they carry the same $I_D$ - so the output transistor **mirrors** the
reference:

$$I_{out} = I_{ref}\,\frac{(W/L)_2}{(W/L)_1}.$$

Scale the width ratio and you scale the copied current (a **current scaling**
mirror). Slide the ratio:

```plot
{"title": "Current mirror: Iout = Iref * (W/L ratio), Iref=50uA (slide ratio)", "xLabel": "device count N (output width = N x reference)", "yLabel": "Iout (uA)", "xRange": [0, 8], "yRange": [0, 400], "grid": true, "controls": [{"name": "Iref", "range": [10, 80], "value": 50, "label": "reference current (uA)"}], "functions": [{"expr": "Iref*x", "label": "Iout"}]}
```

## The flaw and the cascode fix

A basic mirror is only as good as its **output resistance** $r_o$: when the
output node moves, channel-length modulation makes the copied current drift. The
**cascode mirror** stacks a second transistor on top, boosting the output
resistance to roughly $g_m r_o^2$ - a far more ideal current source - at the cost
of voltage headroom.

```mermaid
flowchart LR
  IREF["Iref into M1 (diode-connected)"] --> GATE["shared gate node"]
  GATE --> M2["M2 copies the current"]
  M2 --> CASC["cascode M3 on top -> high ro"]
  CASC --> LOAD["biased load"]
```

## Reference currents: where Iref comes from

The mirror copies a current, but something must **set** it. Options: a resistor
from the supply (simple but supply- and temperature-dependent), a **constant-gm**
bias cell (sets $g_m$, not $I$, stabilizing gain), or a **bandgap**-derived
current (Intermediate course) that is nearly supply- and temperature-independent.

```spice
* Basic NMOS current mirror
M1 ref ref 0 0 nmos W=10u L=1u
M2 out ref 0 0 nmos W=20u L=1u
Iref vdd ref 50u
Vdd vdd 0 1.8
.model nmos NMOS (VTO=0.6 KP=120u LAMBDA=0.1)
.op
```

```python
Iref = 50e-6
ratio = 20 / 10                 # (W/L)_2 / (W/L)_1
Iout = Iref * ratio             # 100 uA copied
gm, ro = 2e-3, 50e3
Rout_basic = ro                 # basic mirror
Rout_cascode = gm * ro * ro     # cascode mirror, much higher
print(Iout, Rout_basic, Rout_cascode)
```

**Real-world:** a single bandgap reference in the corner of a chip feeds a tree
of mirrors that bias hundreds of amplifiers, comparators, and oscillators. Mirror
**matching** (layout, sizing) directly sets the offset and accuracy of the whole
system.

**Next:** the most important analog circuit of all - the differential pair.
