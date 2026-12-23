# Frequency response of amplifiers

Every node in an amplifier has capacitance, and every capacitance with a
resistance makes a **pole** - a frequency where the gain starts to roll off. The
art of high-speed analog is knowing where the poles are.

## Poles, zeros, and the Bode plot

A single RC node gives one pole at $f_p = 1/(2\pi R C)$: flat gain below it,
falling at **-20 dB/decade** above, with -45 degrees of phase right at the pole.
A **zero** does the opposite (gain rises, phase leads). Slide the pole frequency:

```plot
{"title": "Single-pole magnitude response, DC gain 100 (slide pole fp)", "xLabel": "frequency f (Hz, log feel)", "yLabel": "|gain| (V/V)", "xRange": [1, 1000], "yRange": [0, 110], "grid": true, "controls": [{"name": "fp", "range": [5, 200], "value": 30, "label": "pole frequency fp (Hz)"}], "functions": [{"expr": "100/sqrt(1 + (x/fp)^2)", "label": "|A(f)|"}]}
```

## The gain-bandwidth product

For the common-source stage the DC gain is $g_m R$ and the pole is $1/(2\pi R C)$,
so their **product** does not depend on $R$:

$$\text{GBW} = A_0 \cdot f_p = \frac{g_m}{2\pi C}.$$

Push for more gain (bigger $R$) and you lose bandwidth one-for-one. This single
constant governs how you trade gain for speed across the whole chip.

## The Miller effect: the bandwidth killer

A capacitor $C_{gd}$ bridging the input and output of an **inverting** gain stage
looks **far larger** from the input than it is, multiplied by the gain:

$$C_{in,\,Miller} = C_{gd}(1 + |A_v|).$$

A 10 fF gate-drain cap on a gain-of-100 stage acts like ~1 pF on the input -
crushing the bandwidth. This is *the* reason a plain common-source stage is slow,
and why the wideband **cascode** (common-source feeding a common-gate) exists:
the common-gate holds the drain nearly still, so there is almost no voltage swing
across $C_{gd}$ to multiply.

```mermaid
flowchart LR
  IN["input"] --> CS["common-source (gain, but Miller Cgd)"]
  CS --> CASC["cascode: common-gate kills the Miller multiplication"]
  CASC --> OUT["wideband high-gain output"]
```

```spice
* Common-source .ac to see the dominant pole and rolloff
M1 out in 0 0 nmos W=20u L=0.5u
Rd out vdd 20k
Cl out 0 0.5p
Vdd vdd 0 1.8
Vin in 0 0.9 AC 1
.model nmos NMOS (VTO=0.6 KP=120u LAMBDA=0.1)
.ac dec 30 1k 10G
```

```python
import math

gm, R, C, Cgd = 2e-3, 20e3, 0.5e-12, 10e-15
A0 = gm * R
Cin_miller = Cgd * (1 + A0)        # Miller-multiplied input cap
fp = 1 / (2 * math.pi * R * C)     # output pole
gbw = gm / (2 * math.pi * C)       # gain-bandwidth product
print(A0, fp, gbw, Cin_miller)
```

**Real-world:** the GBW number on every op-amp datasheet is this constant; an op-
amp at gain 100 reaches only GBW/100 of bandwidth. Cascodes and Miller
compensation (Intermediate course) are the everyday tools for managing these
poles in real chips.

**Next:** build a common-source Bode plot and a diff-pair transfer curve in code.
