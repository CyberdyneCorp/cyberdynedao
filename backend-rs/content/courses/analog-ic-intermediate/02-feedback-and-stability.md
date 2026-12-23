# Feedback and stability

Raw op-amp gain is huge but sloppy (varies with temperature, device, signal).
**Negative feedback** trades that excess gain for precision, bandwidth, and low
distortion - but if you are careless it turns into an **oscillator**.

## Loop gain sets everything

Wrap the op-amp (open-loop gain $A$) with a feedback factor $\beta$. The closed-
loop gain is

$$A_{cl} = \frac{A}{1 + A\beta} \xrightarrow{A\beta \gg 1} \frac{1}{\beta}.$$

The product **$A\beta$ is the loop gain** - the single most important quantity in
feedback design. Large loop gain means the closed-loop gain depends only on the
(precise, passive) feedback network, not the messy transistor.

## Phase margin: how close to ringing

Each pole adds phase lag. If the loop gain still exceeds 1 (0 dB) when the phase
lag reaches -180 degrees, the negative feedback has become **positive** and the
amplifier oscillates. The **phase margin** is how much phase is left at the
unity-gain frequency:

$$\text{PM} = 180^\circ + \angle A\beta\big|_{|A\beta|=1}.$$

A second-order loop's step response shows the cost: low phase margin rings, ~60
degrees is the sweet spot. Slide the phase margin (here mapped to damping):

```plot
{"title": "Closed-loop step response vs phase margin (slide PM)", "xLabel": "time (normalized)", "yLabel": "output", "xRange": [0, 14], "yRange": [0, 1.8], "grid": true, "controls": [{"name": "PM", "range": [15, 80], "value": 45, "label": "phase margin (deg)"}], "functions": [{"expr": "1 - exp(-PM/40*x)*cos(sqrt(max(0,1-(PM/90)^2))*3*x)", "label": "step response"}]}
```

## Miller compensation: making it stable on purpose

The two-stage op-amp has two close poles - dangerous. **Miller compensation**
puts a small capacitor $C_c$ across the second stage. Through the Miller effect it
becomes a huge effective capacitance, pushing the first pole **way down** (pole
splitting) so the amplifier rolls off to under unity gain before the second pole
adds its phase lag. The unity-gain bandwidth becomes

$$\omega_u \approx \frac{g_{m1}}{C_c}.$$

```mermaid
stateDiagram-v2
  [*] --> TwoClosePoles: uncompensated (rings / oscillates)
  TwoClosePoles --> PoleSplit: add Miller Cc
  PoleSplit --> Stable: dominant pole low, PM ~60 deg
  Stable --> [*]
```

## Slew rate: the large-signal speed limit

Bandwidth is a **small-signal** limit. For big fast steps the output cannot move
faster than the tail current can charge $C_c$:

$$\text{SR} = \frac{I_{tail}}{C_c}.$$

Ask for a faster swing than the slew rate allows and the output ramps in a
straight line, distorting the signal. Slew rate and bandwidth are independent
specs - both matter.

```spice
* Loop-gain test: break the loop, inject, measure A*beta
M1 o1 inp tail 0 nmos W=20u L=0.5u
Cc o2 out 1p
Itail tail 0 100u
Vin inp 0 0.9 AC 1
.model nmos NMOS (VTO=0.6 KP=120u LAMBDA=0.1)
.ac dec 30 10 100Meg
```

```python
import math

gm1, Cc, Itail = 1e-3, 1e-12, 100e-6
wu = gm1 / Cc                       # unity-gain bandwidth (rad/s)
gbw_hz = wu / (2 * math.pi)
slew = Itail / Cc                   # slew rate (V/s)
beta = 0.1                          # feedback factor (gain of 10)
loop_gain_dc = 1e5 * beta
print(gbw_hz, slew, loop_gain_dc)
```

**Real-world:** every op-amp datasheet's "phase margin", "gain-bandwidth", and
"slew rate" come straight from here. Unstable feedback is the classic lab
nightmare - an amplifier that rings or sings until you fix the compensation.

**Next:** the fundamental floor under every signal - noise.
