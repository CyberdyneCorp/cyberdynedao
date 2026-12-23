# Controlled rectifiers & thyristors

A diode rectifier gives a fixed DC. Replace the diodes with **thyristors (SCRs)**
and you can **control** the DC by choosing *when* in each AC half-cycle to turn
them on - the **firing angle** $\alpha$. This **phase control** ruled high-power
AC-DC and AC power control for decades (motor drives, electroplating, HVDC, light
dimmers).

A thyristor **latches**: a gate pulse turns it on, and it stays on until its
current drops to zero (the next zero-crossing turns it off naturally in AC).

For a single-phase controlled rectifier, the average output falls as you delay
the firing:

$$V_{avg} = \frac{V_{m}}{\pi}\,(1 + \cos\alpha) \quad\Rightarrow\quad \text{normalised } \tfrac{1}{2}(1 + \cos\alpha).$$

```plot
{"title": "Controlled rectifier: output falls as the firing angle increases", "xLabel": "firing angle alpha (rad)", "yLabel": "normalized average output", "xRange": [0, 3.1416], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "(1 + cos(x))/2", "label": "Vavg(alpha)"}]}
```

Fire early ($\alpha \to 0$): full output. Fire late ($\alpha \to \pi$): near
zero. A triac is the AC cousin (two SCRs back-to-back) behind the classic
light-dimmer.

```mermaid
flowchart LR
  AC["AC"] --> SCR["thyristor bridge (gate at angle alpha)"]
  GATE["firing control"] --> SCR
  SCR --> DC["controlled DC"]
```

```matlab
Vm = 325; alpha = pi/3;                 % 60 degrees
Vavg = Vm/pi*(1 + cos(alpha));          % controlled average
```

```python
import numpy as np
Vm, alpha = 325, np.pi/3                # 60 degrees
Vavg = Vm/np.pi*(1 + np.cos(alpha))     # controlled average
```

> **Practical insight:** thyristors are slow but handle enormous power and are
> rugged, so they still dominate the **highest-power** AC applications (HVDC,
> large industrial drives). For everything faster/smaller, PWM with MOSFETs/IGBTs
> won.

**Next:** keeping the output steady - closed-loop control.
