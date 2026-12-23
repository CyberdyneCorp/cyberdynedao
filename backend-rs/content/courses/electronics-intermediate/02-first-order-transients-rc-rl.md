# First-order transients: RC & RL

Any circuit with **one** capacitor or inductor (plus resistors) is **first
order**: flip a switch and every voltage and current relaxes exponentially from
its old value to its new one, with one time constant.

- **RC:** $\tau = RC$.
- **RL:** $\tau = L/R$.

The universal first-order response:

$$x(t) = x_\infty + (x_0 - x_\infty)\,e^{-t/\tau}.$$

Charging rises toward the final value; discharging decays toward zero - same
$\tau$, mirror images:

```plot
{"title": "First-order charge vs discharge (same time constant)", "xLabel": "time / tau", "yLabel": "normalized", "xRange": [0, 6], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1 - exp(-x)", "label": "charging", "color": "#2563eb"}, {"expr": "exp(-x)", "label": "discharging", "color": "#dc2626"}]}
```

## Where it bites in practice

- **RC delays** set switch debouncing, reset timing, and the speed limit of
  driving a capacitive load (a long PCB trace, a MOSFET gate).
- **Inductive kick:** open a switch on an inductor (a relay, a motor) and
  $v = L\,di/dt$ spikes huge - which is why you put a **flyback diode** across
  coils to give the current somewhere to go.

```matlab
% RC discharge from 5 V
tau = 1e-3; t = 0:1e-5:5*tau;
vc = 5*exp(-t/tau);
```

```python
import numpy as np
tau = 1e-3
t = np.arange(0, 5*tau, 1e-5)
vc = 5*np.exp(-t/tau)
```

> **Practical insight:** "how fast is this circuit?" almost always reduces to
> "what's the time constant?" Five time constants is the rule-of-thumb for
> "settled."

**Next:** steady sinusoids - phasors and impedance.
