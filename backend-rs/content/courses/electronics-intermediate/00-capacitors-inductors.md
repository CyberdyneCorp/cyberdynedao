# Capacitors & inductors

Resistors dissipate energy; **capacitors** and **inductors** *store* it - and
their voltage/current relationships involve **rates of change**, which is what
makes circuits interesting.

| Component | Stores energy in | Law | Energy |
|-----------|------------------|-----|--------|
| Capacitor $C$ | electric field | $i = C\,\dfrac{dv}{dt}$ | $\tfrac{1}{2}C v^2$ |
| Inductor $L$ | magnetic field | $v = L\,\dfrac{di}{dt}$ | $\tfrac{1}{2}L i^2$ |

The duals of each other: a capacitor **resists voltage change** (its voltage
can't jump), an inductor **resists current change** (its current can't jump).

## Charging a capacitor through a resistor

Connect $V_s$ through $R$ to $C$ and the capacitor voltage rises exponentially
with **time constant** $\tau = RC$:

$$v_C(t) = V_s\left(1 - e^{-t/\tau}\right).$$

After $\tau$ it's at 63%; after $5\tau$ it's essentially full. Slide $\tau$:

```plot
{"title": "Capacitor charging through a resistor", "xLabel": "time (s)", "yLabel": "Vc / Vsource", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "tau", "range": [0.5, 4], "value": 1, "label": "time constant tau = RC (s)"}], "functions": [{"expr": "1 - exp(-x/tau)", "label": "Vc(t)"}]}
```

```matlab
R = 1e3; C = 1e-6; tau = R*C;     % 1 ms
t = 0:1e-5:5*tau;
vc = 5*(1 - exp(-t/tau));
```

```python
import numpy as np
R, C = 1e3, 1e-6
tau = R*C                          # 1 ms
t = np.arange(0, 5*tau, 1e-5)
vc = 5*(1 - np.exp(-t/tau))
```

**Next:** the full first-order transient story - RC and RL.
