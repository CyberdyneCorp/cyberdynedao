# Solar cells and energy harvesting

A **solar cell** is a large photodiode optimized to turn sunlight into power -
the **photovoltaic effect**. Photons with energy above the bandgap create
electron-hole pairs that the junction separates into a voltage and current.

## The IV curve

A solar cell's current-voltage curve is a diode curve shifted down by the
light-generated current $I_L$:

$$I = I_L - I_s\left(e^{V/V_T} - 1\right).$$

Power $P = VI$ is zero at both ends (short circuit: $V=0$; open circuit:
$I=0$) and peaks in between at the **maximum power point (MPP)**. Slide the
illumination and watch the whole curve scale - more sun, more current:

```plot
{"title": "Solar cell I-V curve (slide illumination)", "xLabel": "voltage (V)", "yLabel": "current (A)", "xRange": [0, 0.65], "yRange": [0, 6], "grid": true, "controls": [{"name": "sun", "range": [0.2, 1.2], "value": 1.0, "label": "illumination (suns)"}], "functions": [{"expr": "max(0, 5*sun - 0.0000001*exp(x/0.026))", "label": "I(V)"}]}
```

The corresponding power curve makes the maximum power point obvious - it bulges
to a peak then collapses as the diode turns on:

```plot
{"title": "Solar cell power vs voltage: the maximum power point", "xLabel": "voltage (V)", "yLabel": "power (W)", "xRange": [0, 0.65], "yRange": [0, 2.5], "grid": true, "functions": [{"expr": "x*max(0, 5 - 0.0000001*exp(x/0.026))", "label": "P = V*I"}]}
```

## Efficiency and its limits

Key figures of merit:

- **Open-circuit voltage** $V_{oc}$ and **short-circuit current** $I_{sc}$.
- **Fill factor** $FF = \dfrac{V_{mp} I_{mp}}{V_{oc} I_{sc}}$ - how "square" the
  curve is.
- **Efficiency** $\eta = \dfrac{P_{max}}{P_{sunlight}}$.

A single-junction silicon cell is capped near the **Shockley-Queisser limit**
(~33%) because low-energy photons are not absorbed and high-energy ones waste
their excess as heat. Real silicon panels reach ~20-22%. **Multi-junction** cells
stack different bandgaps to grab more of the spectrum and exceed 45% under
concentrated light.

## Energy harvesting and MPP tracking

Because the MPP moves with sun and temperature, panels use a **maximum power point
tracker (MPPT)** - a switching converter (from the power-electronics track) that
continuously loads the panel at its sweet spot. The same photovoltaic idea, scaled
down, harvests indoor light to run sensors and IoT nodes battery-free.

```matlab
IL = 5; Is = 1e-9; Vt = 0.026;    % photocurrent, sat. current, thermal V
V = linspace(0, 0.6, 200);
I = IL - Is*(exp(V/Vt) - 1);
P = V.*I;  [Pmax, k] = max(P);    % maximum power point
```

```python
import numpy as np
IL, Is, Vt = 5, 1e-9, 0.026
V = np.linspace(0, 0.6, 200)
I = IL - Is*(np.exp(V/Vt) - 1)
P = V*I
Pmax = P.max()                    # maximum power point
```

> **Real-world hook:** rooftop and utility solar, satellite power, solar-powered
> calculators, and self-powered IoT sensors all ride this IV curve. MPPT inverters
> squeeze every watt; multi-junction cells power Mars rovers and concentrators.

**Next:** where photonics is heading - emerging technologies.
