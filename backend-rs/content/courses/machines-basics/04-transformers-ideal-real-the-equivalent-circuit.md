# Transformers: ideal, real & the equivalent circuit

A **transformer** has no moving parts, yet it is the workhorse that makes the
entire power grid possible: it trades **voltage for current** (and back) at
constant power, using only Faraday's law and a shared iron core.

## The ideal transformer: the turns ratio

Two coils share one magnetic core. The same changing flux links both, so the
voltages scale with the **turns ratio** $a = N_1/N_2$, and - because power in
equals power out - the currents scale inversely:

$$\frac{V_1}{V_2} = \frac{N_1}{N_2} = a, \qquad \frac{I_1}{I_2} = \frac{N_2}{N_1} = \frac{1}{a}.$$

A step-down transformer ($a > 1$) drops voltage and **raises** current. Slide the
turns ratio and watch secondary voltage and current trade off (primary fixed at
230 V, 2 A):

```plot
{"title": "Ideal transformer trades voltage for current (slide turns ratio a)", "xLabel": "(unused axis)", "yLabel": "secondary value", "xRange": [0, 1], "yRange": [0, 500], "grid": true, "controls": [{"name": "a", "range": [0.5, 10], "value": 2, "label": "turns ratio a = N1/N2"}], "functions": [{"expr": "230/a", "label": "V2 = V1/a (V)", "color": "#2563eb"}, {"expr": "2*a", "label": "I2 = I1*a (A)", "color": "#dc2626"}]}
```

## The real transformer and its equivalent circuit

A real transformer is not perfect. The standard **equivalent circuit** adds:

| Non-ideality | Modelled by | Cause |
|--------------|-------------|-------|
| Winding resistance | $R_1, R_2$ | copper $I^2R$ loss |
| Leakage flux | $X_1, X_2$ | flux that misses the other coil |
| Magnetizing current | $X_m$ | finite core permeability |
| Core loss | $R_c$ | hysteresis + eddy currents |

```mermaid
flowchart LR
  V1["V1"] --> R1["R1 + jX1"] --> CORE["shunt: Rc || jXm"]
  CORE --> R2["R2 + jX2 (referred)"] --> V2["V2 / load"]
```

## Losses and efficiency

Two loss families: **copper losses** $I^2R$ (grow with load) and **core losses**
(roughly constant with voltage). Efficiency peaks where they are equal, and good
power transformers hit **98-99%**. The same physics shrinks down to the little
"wall wart" charger and scales up to a 500 MVA grid transformer.

```matlab
N1 = 1000; N2 = 100; V1 = 230;
a = N1/N2;                       % 10
V2 = V1/a;                       % 23 V
I2 = 5; I1 = I2/a;               % current scales inversely
```

```python
N1, N2, V1 = 1000, 100, 230
a = N1/N2                        # 10
V2 = V1/a                        # 23 V
I2 = 5; I1 = I2/a                # current scales inversely
```

> **Real-world insight:** transmitting power at **high voltage / low current**
> slashes line losses ($P_{loss} = I^2 R$), which is the whole reason the grid is
> AC - transformers step up to hundreds of kV for transport and back down for use.

**Next:** the three-wire system the grid actually runs on.
