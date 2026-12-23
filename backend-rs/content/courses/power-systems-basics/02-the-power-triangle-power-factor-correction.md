# The power triangle & power-factor correction

The three powers are not independent - they form a right triangle:

$$S^2 = P^2 + Q^2, \qquad S = P + jQ \;(\text{complex power}).$$

Real power $P$ is the base, reactive power $Q$ is the height, apparent power $S$
is the hypotenuse, and the angle between $P$ and $S$ is the same $\phi$ whose
cosine is the power factor.

```mermaid
flowchart LR
  P["real power P (W)"] --> S["apparent power S (VA)"]
  P --> Q["reactive power Q (var)"]
  Q --> S
```

Slide the power factor and watch the reactive height $Q$ grow as pf drops (with
$P$ fixed at 8 kW, $Q = P\tan(\arccos(\text{pf}))$):

```plot
{"title": "Reactive power needed vs power factor (P fixed at 8 kW)", "xLabel": "power factor (cos phi)", "yLabel": "reactive power Q (kvar)", "xRange": [0.5, 1], "yRange": [0, 14], "grid": true, "functions": [{"expr": "8*tan(acos(x))", "label": "Q = P tan(phi)"}]}
```

## Correcting the power factor

An inductive load (a motor) absorbs reactive power. Put a **capacitor** in
parallel and it *supplies* reactive power locally, cancelling the motor's $Q$ so
the grid only has to deliver the real power. This is **power-factor correction**.

The capacitor's reactive support needed to move from $\text{pf}_1$ to a better
$\text{pf}_2$ is:

$$Q_C = P\left(\tan\phi_1 - \tan\phi_2\right).$$

Slide the target power factor and see how much capacitor support a 50 kW load
needs:

```plot
{"title": "Capacitor kvar to correct a 50 kW load from pf 0.75 (slide target pf)", "xLabel": "target power factor", "yLabel": "capacitor support Qc (kvar)", "xRange": [0.8, 1], "yRange": [0, 35], "grid": true, "controls": [{"name": "pf2", "range": [0.85, 0.99], "value": 0.95, "label": "target pf"}], "functions": [{"expr": "50*(tan(acos(0.75)) - tan(acos(pf2)))", "label": "Qc needed"}]}
```

## Real-world example

Big industrial sites install **capacitor banks** (rows of switched capacitors) on
their main bus. A factory running at pf 0.75 might add 25 kvar of capacitors to
reach pf 0.95, cutting line current ~20% and erasing the utility's pf penalty.
Utilities do the same on distribution feeders to free up cable and transformer
capacity.

```matlab
P = 50e3; pf1 = 0.75; pf2 = 0.95;
Qc = P*(tan(acos(pf1)) - tan(acos(pf2)));   % capacitor kvar
```

```python
import numpy as np
P = 50e3; pf1 = 0.75; pf2 = 0.95
Qc = P*(np.tan(np.arccos(pf1)) - np.tan(np.arccos(pf2)))  # capacitor var
```

> **Practical insight:** over-correcting (too much capacitance) pushes the pf
> *leading*, which can raise voltage and cause resonance with the system
> inductance. Aim for ~0.95-0.98, not exactly 1.0.

**Next:** why the grid uses three phases instead of one.
