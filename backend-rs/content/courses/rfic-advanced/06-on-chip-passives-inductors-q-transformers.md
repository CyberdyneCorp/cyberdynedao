# On-chip passives: inductors, Q & transformers

Tanks, matching and PLLs all need inductors — but on silicon an inductor is a
**spiral** of metal over a lossy, conductive substrate, and it is the *worst*
component on the chip. Its **quality factor**

$$Q = \frac{\omega L}{R_s}$$

is limited by metal series resistance $R_s$, skin effect, and **substrate eddy
currents** that couple through the silicon. On-chip $Q$ is typically only
$5\text{–}20$ (versus hundreds for a discrete coil), and it directly caps
oscillator phase noise (Leeson) and filter selectivity.

Design levers: thick top **metal**, wider/optimal turn width, **patterned ground
shields** to break substrate eddy currents, and not over-sizing $L$ (self-resonance
from parasitic capacitance sets a usable ceiling). The plot shows the classic
**$Q$ peak**: $Q$ rises with frequency until losses and self-resonance pull it back
down — you design the inductor so its peak sits in your band.

```plot
{"title": "On-chip spiral inductor Q peaks, then self-resonance kills it", "xLabel": "frequency (GHz)", "yLabel": "quality factor Q", "xRange": [0.5, 12], "yRange": [0, 16], "functions": [{"expr": "14*exp(-(x-4)^2/12)", "label": "Q(f)", "color": "#2563eb"}], "points": [{"x": 4, "y": 14, "label": "Q peak (design here)", "color": "#16a34a", "size": 7}, {"x": 10, "y": 4, "label": "near self-resonance", "color": "#dc2626", "size": 6}]}
```

**Transformers** (two coupled spirals) are workhorses too: they provide
**impedance transformation** (turns ratio), **single-ended ↔ differential**
conversion (**baluns**), DC isolation and bias injection. They appear in
differential LNAs, mixers and PA output combiners.

```mermaid
flowchart LR
  PRI["primary coil (single-ended in)"] -->|"magnetic coupling k"| SEC["secondary coil"]
  SEC --> DIFF["differential / matched out"]
  PRI --> BIAS["DC bias injected at center tap"]
```

**Next:** even with great devices, the *layout* can wreck the RFIC.
