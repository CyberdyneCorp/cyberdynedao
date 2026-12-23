# Machine losses, efficiency & thermal limits

No machine is perfect: some input power becomes heat instead of motion.
Understanding **where** the losses go tells you how to size, cool, and rate a
motor - and ultimately, **heat**, not magnetics, sets a machine's continuous
power.

## The loss budget

| Loss | Scales with | Cause |
|------|-------------|-------|
| **Copper (I^2R)** | current^2 (load^2) | winding resistance |
| **Iron / core** | frequency, flux^2 | hysteresis + eddy currents |
| **Mechanical** | speed | friction + windage |
| **Stray load** | load | leakage, harmonics |

Copper losses dominate at heavy load; iron and mechanical losses are roughly
fixed once the machine spins. Efficiency is

$$\eta = \frac{P_{out}}{P_{out} + P_{loss}}.$$

Because copper loss grows as load squared while fixed losses stay put, efficiency
**rises**, peaks, then falls - a motor run far below its rating is inefficient.
Slide the fixed-loss level:

```plot
{"title": "Motor efficiency vs load: peaks where fixed = copper loss (slide fixed loss)", "xLabel": "load fraction", "yLabel": "efficiency", "xRange": [0.05, 1.2], "yRange": [0, 1], "grid": true, "controls": [{"name": "Pf", "range": [0.02, 0.15], "value": 0.05, "label": "fixed loss (p.u.)"}], "functions": [{"expr": "x/(x + Pf + 0.08*x*x)", "label": "efficiency", "color": "#16a34a"}]}
```

## Thermal limits set the real rating

Every loss becomes heat in the windings. The insulation class (A, B, F, H) sets
the maximum winding temperature; exceed it and insulation life **halves for every
~10 C** over rating. The machine warms toward a steady temperature with a thermal
**time constant** of minutes - so a motor can briefly **overload** (high peak
torque) but only for short bursts before it cooks:

```plot
{"title": "Winding temperature rise under overload (slide overload)", "xLabel": "time (minutes)", "yLabel": "temperature rise (C)", "xRange": [0, 60], "yRange": [0, 180], "grid": true, "controls": [{"name": "OL", "range": [1, 2.5], "value": 1.5, "label": "overload factor"}], "functions": [{"expr": "100*OL*OL*(1 - exp(-x/12))", "label": "temp rise", "color": "#dc2626"}]}
```

The dashed mental line is the insulation limit: a 1x load settles safely; a 2x
overload blows past it within minutes.

```mermaid
flowchart LR
  PIN["electrical input"] --> CU["copper loss"]
  PIN --> FE["iron loss"]
  PIN --> POUT["mechanical output"]
  POUT --> MECH["friction + windage"]
  CU --> HEAT["heat -> winding temperature"]
  FE --> HEAT
```

```matlab
Pout = 7500; Pcu = 350; Pfe = 200; Pmech = 90;   % watts
eta = Pout/(Pout + Pcu + Pfe + Pmech);            % ~0.92
```

```python
Pout, Pcu, Pfe, Pmech = 7500, 350, 200, 90
eta = Pout/(Pout + Pcu + Pfe + Pmech)             # ~0.92
```

> **Real-world insight:** an EV motor can deliver huge **peak** torque for a few
> seconds (launch) but its **continuous** rating is far lower - limited entirely
> by how fast the cooling can pull heat out of the copper.

**Next:** simulate the induction torque-speed curve yourself.
