# Impedance matching: quarter-wave, stub & L-networks

**Matching** means inserting a lossless network between source and load so the
source sees its own $Z_0$ - no reflection, maximum power transfer, no standing
wave to stress the amplifier. Three classic techniques cover most cases.

## 1. The quarter-wave transformer

A line of length $\lambda/4$ acts as an impedance inverter. To match a real load
$R_L$ to $Z_0$, insert a quarter-wave section whose impedance is the **geometric
mean**:

$$Z_1 = \sqrt{Z_0\,R_L}.$$

To match a 100 ohm load to a 50 ohm line you need a 70.7 ohm quarter-wave line.
The catch: it is only exact at one frequency (and odd harmonics), so its
bandwidth is limited. The match degrades as you move off the design frequency:

```plot
{"title": "Quarter-wave transformer: |Gamma| vs frequency (slide load RL)", "xLabel": "frequency / f0", "yLabel": "|Gamma| at input", "xRange": [0.3, 1.7], "yRange": [0, 0.5], "grid": true, "controls": [{"name": "RL", "range": [60, 200], "value": 100, "label": "load RL (ohm), Z0=50"}], "functions": [{"expr": "abs((RL-50)/(RL+50)) * abs(cos(pi/2*x)) / sqrt(1 - (1-(RL-50)*(RL-50)/((RL+50)*(RL+50)))*sin(pi/2*x)*sin(pi/2*x))", "label": "|Gamma(f)|"}]}
```

## 2. Stub matching

A **stub** is a short open- or short-circuited line stub placed in shunt (or
series). Because a shorted/open stub presents a pure reactance that varies with
its length, you can dial in exactly the susceptance needed to cancel the load and
land on the chart center. A **single-stub tuner** has two knobs (stub position
and stub length); a **double-stub tuner** trades position for a second stub.

## 3. The L-network (lumped elements)

At lower microwave frequencies, two reactive elements (one series, one shunt) in
an **L** shape match any load to any source. The choice of which element is
series vs shunt, and inductor vs capacitor, depends on whether you need to move
the load into or out of the unit circle on the Smith chart.

```mermaid
flowchart LR
  SRC["source Z0"] --> X1["series X"]
  X1 --> NODE(("node"))
  NODE --> X2["shunt B"]
  X2 --> GND["gnd"]
  NODE --> LOAD["load ZL"]
```

The L-network's **loaded Q** (hence bandwidth) is set by the impedance ratio you
are transforming - large ratios force high Q and narrow bandwidth.

## Real applications

- **Antenna matching networks** in every phone and Wi-Fi radio.
- **Power amplifier output matching** to squeeze out efficiency.
- **Quarter-wave transformers** are printed directly as tapered microstrip on RF
  boards.

```matlab
Z0 = 50; RL = 100;
Z1 = sqrt(Z0*RL);                 % quarter-wave: 70.7 ohm
% L-network to match RL > Z0: shunt C then series L
Q = sqrt(RL/Z0 - 1);              % network Q
```

```python
import numpy as np
Z0, RL = 50, 100
Z1 = np.sqrt(Z0*RL)               # 70.7 ohm quarter-wave
Q = np.sqrt(RL/Z0 - 1)            # L-network Q
```

> **Practical insight:** matching is always a **bandwidth vs simplicity** trade.
> A single L-network or quarter-wave section is narrowband; multi-section
> transformers and tapered lines buy bandwidth at the cost of size.

**Next:** when wires give up - waveguides and resonators.
