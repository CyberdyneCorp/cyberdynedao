# State of health & aging

A cell that holds $80\%$ of its original capacity is still "full" at $100\%$ SoC -
it just holds less. **State of health (SoH)** tracks that wear so the BMS can
keep SoC honest and predict end of life.

## Two faces of aging

- **Capacity fade** - usable Ah shrinks. The natural SoH metric:

$$SoH_{cap} = \frac{Q_{now}}{Q_{new}} \times 100\%.$$

- **Resistance (power) fade** - $R_0$ grows, so the cell sags more and delivers
  less peak power. A second SoH metric:

$$SoH_{res} = \frac{R_{new}}{R_{now}} \times 100\%.$$

End of life is often defined as SoH reaching $80\%$ (capacity) or $R_0$
doubling - whichever the application cares about (an EV cares about range,
a power tool about peak current).

## What drives it: calendar vs cycle aging

- **Cycle aging** - wear per charge-discharge cycle (mechanical stress, lithium
  plating). Worse at high C-rate and deep depth-of-discharge.
- **Calendar aging** - wear just from **time**, even idle. Worse at high
  temperature and high SoC.

Both accelerate sharply with **temperature** - a rough rule is that life roughly
**halves for every 10 C** rise. Slide temperature to see cycle life collapse:

```plot
{"title": "Cycle life collapses with temperature (slide reference life)", "xLabel": "average temperature (C)", "yLabel": "cycle life (cycles)", "xRange": [10, 60], "yRange": [0, 6000], "grid": true, "controls": [{"name": "L25", "range": [2000, 5000], "value": 3000, "label": "cycle life at 25 C"}], "functions": [{"expr": "L25*pow(0.5, (x-25)/10)", "label": "cycle life (halves per +10 C)"}]}
```

Shallow cycling helps too: discharging only the middle band of the pack many
times is far gentler than full $0$-to-$100\%$ cycles. Slide the depth-of-discharge:

```plot
{"title": "Shallow cycling lasts longer: cycles vs depth-of-discharge (slide DoD)", "xLabel": "depth of discharge (%)", "yLabel": "achievable cycles", "xRange": [10, 100], "yRange": [0, 12000], "grid": true, "controls": [{"name": "base", "range": [1500, 4000], "value": 2500, "label": "full-cycle life"}], "functions": [{"expr": "base*100/x", "label": "cycles ~ base*100/DoD"}]}
```

```matlab
Qnew = 3.0; Qnow = 2.55;               % Ah
soh = Qnow/Qnew * 100;                 % 85% state of health
Rnew = 0.03; Rnow = 0.05;
soh_pow = Rnew/Rnow * 100;             % 60% power SoH
```

```python
Qnew, Qnow = 3.0, 2.55                 # Ah
soh = Qnow/Qnew * 100                  # 85% state of health
Rnew, Rnow = 0.03, 0.05
soh_pow = Rnew/Rnow * 100              # 60% power SoH
```

> **Practical insight:** SoH feeds back into SoC: the gauge must divide by the
> **present** capacity, not the nameplate. EVs estimate SoH continuously and use
> it to update the displayed range and to schedule warranty decisions.

**Next:** why cells in a pack drift apart - and how to fix it.
