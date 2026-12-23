# Fault analysis: symmetrical faults & symmetrical components

A **fault** is an abnormal connection - a line touching ground, two phases
shorting - that lets enormous currents flow. Sizing breakers and setting relays
requires knowing **how big** that current will be.

## Symmetrical (three-phase) faults

The worst-case symmetrical fault shorts all three phases together. The fault
current is set by the source voltage and the **Thevenin impedance** seen at the
fault point:

$$I_{fault} = \frac{V_{prefault}}{Z_{th}} = \frac{1.0\;\text{pu}}{Z_{th}}.$$

In per-unit this is beautifully simple. A small $Z_{th}$ (a "strong" bus close to
big generators) means a **huge** fault current. Slide the impedance and watch the
fault current blow up as the bus gets stronger:

```plot
{"title": "Fault current vs Thevenin impedance (1.0 pu prefault voltage)", "xLabel": "Thevenin impedance Zth (pu)", "yLabel": "fault current (pu)", "xRange": [0.05, 0.5], "yRange": [0, 22], "grid": true, "controls": [{"name": "V", "range": [0.9, 1.1], "value": 1, "label": "prefault voltage (pu)"}], "functions": [{"expr": "V/x", "label": "I_fault = V / Zth"}]}
```

## Unsymmetrical faults & symmetrical components

Most real faults (single line-to-ground is the commonest) are **unbalanced** - the
three phases differ. The trick that tames them is **symmetrical components**:
decompose any unbalanced set of three phasors into three **balanced** sets:

- **Positive sequence** - normal balanced rotation (a, b, c).
- **Negative sequence** - balanced but reversed rotation (a, c, b).
- **Zero sequence** - all three in phase together (flows in the neutral/ground).

$$V_a = V_0 + V_1 + V_2.$$

Each sequence has its own network ($Z_0, Z_1, Z_2$); you connect them differently
for each fault type (series for line-to-ground, parallel for line-to-line), solve
the simple balanced circuit, then transform back.

```mermaid
flowchart LR
  UNBAL["unbalanced 3-phase fault"] --> DECOMP["decompose"]
  DECOMP --> POS["positive seq Z1"]
  DECOMP --> NEG["negative seq Z2"]
  DECOMP --> ZERO["zero seq Z0"]
  POS --> SOLVE["solve as balanced"]
  NEG --> SOLVE
  ZERO --> SOLVE
```

## Real-world example

Switchgear is rated by its **interrupting capacity** (e.g. "40 kA"). The
short-circuit study computes the fault current at every bus to make sure every
breaker can interrupt its worst case - and that relays see enough current to trip.
Underrate a breaker and a fault can literally explode it.

```matlab
Zth = 0.1 + 0.0j;                  % Thevenin impedance at the bus (pu)
Ifault_pu = 1.0/abs(Zth);          % 10 pu
Ibase = 100e6/(sqrt(3)*138e3);     % base current (A)
Ifault_A = Ifault_pu*Ibase;        % actual fault current
```

```python
import numpy as np
Zth = 0.1 + 0.0j                   # Thevenin impedance at the bus (pu)
Ifault_pu = 1.0/abs(Zth)           # 10 pu
Ibase = 100e6/(np.sqrt(3)*138e3)   # base current (A)
Ifault_A = Ifault_pu*Ibase         # actual fault current
```

**Next:** the devices that detect and clear those faults.
