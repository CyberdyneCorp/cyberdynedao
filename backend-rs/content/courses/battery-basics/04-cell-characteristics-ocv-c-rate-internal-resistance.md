# Cell characteristics: OCV, C-rate & internal resistance

A datasheet voltage is a lie of omission. A real cell's terminal voltage depends
on how full it is, how hard you pull, and its internal losses.

## Open-circuit voltage (OCV) vs state of charge (SoC)

With no load, a rested cell settles to its **open-circuit voltage**, and OCV is a
**function of state of charge** - the fraction of capacity remaining,
$0$ to $1$. The OCV-SoC curve is the cell's fingerprint. A Li-ion cell sags
gently across the middle; an **LFP** cell is famously **flat** (great for
cycling, hard for SoC estimation):

```plot
{"title": "OCV vs state of charge: Li-ion vs flat LFP", "xLabel": "state of charge SoC", "yLabel": "open-circuit voltage (V)", "xRange": [0, 1], "yRange": [2.8, 4.3], "grid": true, "functions": [{"expr": "3.3 + 0.9*x - 0.25*exp(-12*x) + 0.15*exp(8*(x-1))", "label": "Li-ion (NMC)", "color": "#2563eb"}, {"expr": "3.1 + 0.35*x - 0.2*exp(-25*x) + 0.12*exp(20*(x-1))", "label": "LFP (flat)", "color": "#16a34a"}]}
```

## C-rate: how fast, relative to capacity

The **C-rate** normalises current to capacity. **1C** discharges the full
capacity in one hour; **2C** in half an hour; **0.5C** in two hours.

$$I = C_{rate} \times Q, \qquad t_{ideal} = \frac{1}{C_{rate}}\ \text{hours}.$$

A $3\,$Ah cell at $2$C draws $6\,$A. Talking in C-rate lets one spec cover cells
of any size.

## Internal resistance and the discharge curve

A cell has **internal resistance** $R_0$, so under load the terminal voltage
drops below OCV:

$$V_{term} = \text{OCV}(SoC) - I\,R_0.$$

That is why the **discharge curve** (voltage vs time/capacity) sags more at high
current, and why the cell warms up ($P_{loss} = I^2 R_0$). Slide the current and
watch the whole discharge curve drop:

```plot
{"title": "Discharge curve sags under load: Vterm = OCV(SoC) - I*R0 (slide current)", "xLabel": "discharged capacity (fraction)", "yLabel": "terminal voltage (V)", "xRange": [0, 1], "yRange": [2.8, 4.3], "grid": true, "controls": [{"name": "I", "range": [0, 8], "value": 2, "label": "discharge current (A)"}], "functions": [{"expr": "3.3 + 0.9*(1-x) - 0.25*exp(-12*(1-x)) + 0.15*exp(8*((1-x)-1)) - I*0.05", "label": "Vterm under load"}]}
```

```matlab
Q = 3.0; Crate = 2;  R0 = 0.05;   % Ah, C, ohm
I = Crate * Q;                    % 6 A
Vdrop = I * R0;                   % 0.3 V sag
Ploss = I^2 * R0;                 % 1.8 W heating
```

```python
Q, Crate, R0 = 3.0, 2, 0.05       # Ah, C, ohm
I = Crate * Q                     # 6 A
Vdrop = I * R0                    # 0.3 V sag
Ploss = I**2 * R0                 # 1.8 W heating
```

> **Practical insight:** a flat OCV curve (LFP) is wonderful for delivering
> steady voltage but a nightmare for estimating SoC from voltage alone - a tiny
> voltage error maps to a huge SoC error. That is why the next courses lean on
> coulomb counting and Kalman filters.

**Next:** turning these effects into a circuit you can simulate.
