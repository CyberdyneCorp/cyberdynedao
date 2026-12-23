# Resonant tanks & matching networks

The workhorse of narrowband RF is the **LC resonant tank**. A parallel
inductor and capacitor exchange energy and present a sharp impedance peak at the
**resonant frequency**

$$f_0 = \frac{1}{2\pi\sqrt{LC}}.$$

Its sharpness is the **quality factor** $Q = f_0 / \Delta f$ (centre over
$-3\,\text{dB}$ bandwidth). High $Q$ → narrow, selective, low-loss; low $Q$ →
broad. Tanks set the frequency of oscillators, the selectivity of filters and
the load of tuned amplifiers.

The plot shows two tanks at the same $f_0$ but different $Q$ — higher $Q$ gives a
taller, narrower peak.

```plot
{"title": "Resonant tank response: sharpness set by Q", "xLabel": "frequency (GHz)", "yLabel": "relative response", "xRange": [1.5, 3.5], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1 + (20*(x-2.4)/2.4)^2)", "label": "high Q (sharp)", "color": "#2563eb"}, {"expr": "1/sqrt(1 + (6*(x-2.4)/2.4)^2)", "label": "low Q (broad)", "color": "#dc2626"}], "points": [{"x": 2.4, "y": 1, "label": "f₀ = 2.4 GHz", "color": "#16a34a", "size": 6}]}
```

To match arbitrary impedances we build **L, π and T networks** from two or three
reactances. The choice trades **bandwidth** against the **transformation ratio**:

```mermaid
flowchart LR
  SRC["source Z_S"] --> L1["L-match: 1 series + 1 shunt (2 elements)"]
  L1 --> PI["π-match: shunt–series–shunt (3 elements)"]
  PI --> T1["T-match: series–shunt–series (3 elements)"]
  T1 --> LOAD["load Z_L (e.g. 50 Ω)"]
```

- **L-match** — simplest; ratio and bandwidth are coupled (no free choice).
- **π / T** — extra element lets you set the loaded $Q$ (bandwidth) independently.

These networks turn the Smith-chart "move to the centre" into real $L$ and $C$
values — the bridge from theory to a built RF circuit.

**Next:** test what you've learned.
