# Inductor & capacitor design (ripple)

The inductor doesn't carry a flat current - it carries a DC average with a
**triangular ripple** as it charges and discharges each cycle. For a buck:

$$\Delta i_L = \frac{(V_{in} - V_{out})\,D}{L\,f_{sw}}.$$

Bigger $L$ or higher $f_{sw}$ = smaller ripple. Slide $L$ and watch the inductor
current ripple shrink:

```plot
{"title": "Inductor current: DC average + triangular ripple (slide L)", "xLabel": "time", "yLabel": "inductor current (A)", "xRange": [0, 2], "yRange": [0, 8], "grid": true, "controls": [{"name": "L", "range": [0.5, 4], "value": 1, "label": "inductance (relative)"}], "functions": [{"expr": "3 + (2/L)*(mod(x*3, 1) - 0.5)", "label": "iL(t)"}]}
```

## CCM vs DCM

- **Continuous conduction mode (CCM)** - inductor current never reaches zero.
  Clean behaviour, the conversion ratios from the last lesson hold.
- **Discontinuous conduction mode (DCM)** - at light load the current hits zero
  and sits there each cycle; the ratio becomes load-dependent. Converters often
  slip into DCM at light load.

The boundary is set by the load and $L$: too little inductance or too light a
load and you fall into DCM.

## Output capacitor

The output capacitor absorbs the inductor's ripple current, leaving a small
**output voltage ripple**:

$$\Delta V_{out} \approx \frac{\Delta i_L}{8\,f_{sw}\,C_{out}} \;(+\; \Delta i_L \cdot ESR).$$

In real caps the **equivalent series resistance (ESR)** often dominates the
ripple - which is why low-ESR ceramics and polymer caps matter.

```matlab
Vin=12; Vout=5; D=Vout/Vin; L=10e-6; fsw=500e3;
diL = (Vin-Vout)*D/(L*fsw);        % inductor ripple current
```

```python
Vin, Vout, L, fsw = 12, 5, 10e-6, 500e3
D = Vout/Vin
diL = (Vin-Vout)*D/(L*fsw)         # inductor ripple current
```

> **Practical insight:** design for ~20-40% inductor ripple (a common rule):
> too little wastes inductor size, too much hurts ripple and pushes you into
> DCM. Then size $C_{out}$ (and pick its ESR) for the output ripple you can
> tolerate.

**Next:** squeezing out the diode loss - synchronous rectification.
