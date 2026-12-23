# PWM: controlling power by switching

You can't easily make a switch "half on" without wasting power - so instead you
turn it fully on and off rapidly and vary the **fraction of time it's on**. That
fraction is the **duty cycle** $D$, and the technique is **pulse-width
modulation (PWM)**.

The **average** of a PWM signal switching between 0 and $V_{in}$ is simply

$$V_{avg} = D\,V_{in}, \qquad D = \frac{t_{on}}{t_{on} + t_{off}} \in [0, 1].$$

Slide the duty cycle and watch the pulse train and its average:

```plot
{"title": "PWM (Vin=12 V): output toggles, its average = D x Vin (slide D)", "xLabel": "time", "yLabel": "voltage (V)", "xRange": [0, 2], "yRange": [-1, 13], "grid": true, "controls": [{"name": "D", "range": [0.1, 0.9], "value": 0.35, "label": "duty cycle D"}], "functions": [{"expr": "(mod(x*5, 1) < D)*12", "label": "PWM output"}, {"expr": "D*12", "label": "average = D x 12", "color": "#dc2626"}]}
```

## Recovering the average: the LC filter

A **low-pass LC filter** after the switch passes the DC average and blocks the
switching ripple - so the load sees a smooth voltage near $D\,V_{in}$, with
almost no loss (an inductor and capacitor store energy rather than burning it).
That switch + LC filter **is** the buck converter (two lessons from now).

The **switching frequency** $f_{sw}$ sets how small the filter can be: higher
$f_{sw}$ = smaller L and C, but more switching loss.

```matlab
Vin = 12; D = 0.35;
Vavg = D*Vin;                 % 4.2 V
fsw = 100e3; Tsw = 1/fsw;     % 10 us period
ton = D*Tsw;                  % on-time
```

```python
Vin, D = 12, 0.35
Vavg = D*Vin                  # 4.2 V
fsw = 100e3; Tsw = 1/fsw      # 10 us period
ton = D*Tsw                   # on-time
```

> **Practical insight:** PWM is everywhere - converters, motor drives, class-D
> audio, LED dimming. The same idea (vary the on-time, filter the average) scales
> from a dimmer to a megawatt inverter.

**Next:** getting DC from the AC line - rectifiers.
