# Buck, boost & buck-boost converters

Three non-isolated converters cover most DC-DC needs. The key tool to analyse
them is **volt-second balance**: in steady state the inductor's average voltage
over a switching period is **zero** (otherwise its current would ramp forever).
Apply it and the conversion ratios fall out:

| Converter | Does | $V_{out}$ |
|-----------|------|-----------|
| **Buck** | step down | $D\,V_{in}$ |
| **Boost** | step up | $\dfrac{V_{in}}{1 - D}$ |
| **Buck-boost** | up or down (inverted) | $-\dfrac{D}{1 - D}\,V_{in}$ |

```plot
{"title": "Conversion ratio vs duty cycle (slide Vin)", "xLabel": "duty cycle D", "yLabel": "Vout (V)", "xRange": [0.05, 0.8], "yRange": [-60, 90], "grid": true, "controls": [{"name": "Vin", "range": [5, 20], "value": 12, "label": "Vin (V)"}], "functions": [{"expr": "Vin*x", "label": "buck", "color": "#2563eb"}, {"expr": "Vin/(1-x)", "label": "boost", "color": "#16a34a"}, {"expr": "-Vin*x/(1-x)", "label": "buck-boost", "color": "#dc2626"}]}
```

Notice the **boost** ratio runs away as $D \to 1$ - you can't boost arbitrarily
high in practice (parasitic resistances cap it and efficiency collapses).

## How boost steps *up*

When the switch is on, the inductor charges from $V_{in}$ (storing energy); when
it turns off, the inductor's voltage **adds in series** with $V_{in}$, pushing a
higher voltage onto the output cap through the diode. Energy, not magic: it
trades current for voltage.

```matlab
Vin = 5; D = 0.6;
Vbuck = Vin*D;            % 3 V
Vboost = Vin/(1-D);       % 12.5 V
Vbb = -Vin*D/(1-D);       % -7.5 V
```

```python
Vin, D = 5, 0.6
Vbuck = Vin*D             # 3 V
Vboost = Vin/(1-D)        # 12.5 V
Vbb = -Vin*D/(1-D)        # -7.5 V
```

> **Practical insight:** pick **buck** to step down, **boost** to step up,
> **buck-boost** (or its cousin SEPIC/Cuk) when the input can be above *or* below
> the output - e.g. a battery that sags from 4.2 V to 3.0 V feeding a 3.3 V rail.

**Next:** sizing the inductor and capacitor - ripple.
