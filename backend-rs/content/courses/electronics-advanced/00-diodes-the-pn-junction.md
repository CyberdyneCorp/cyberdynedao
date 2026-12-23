# Diodes & the PN junction

Everything active starts with the **semiconductor**. Dope silicon to make
**n-type** (extra electrons) and **p-type** (holes), join them, and the **PN
junction** conducts strongly one way and barely the other - a **diode**, the
electronic one-way valve.

Its current grows **exponentially** with voltage (the Shockley equation):

$$I = I_s\left(e^{V/(n V_T)} - 1\right), \qquad V_T \approx 26\,\text{mV at room temp}.$$

That sharp "knee" near 0.6-0.7 V (for silicon) is why we often model a conducting
diode as a fixed ~0.7 V drop:

```plot
{"title": "Diode I-V curve: the exponential knee near 0.6 V", "xLabel": "forward voltage V (V)", "yLabel": "current (mA)", "xRange": [0, 0.8], "yRange": [0, 80], "grid": true, "functions": [{"expr": "max(0, 8*exp((x-0.6)/0.05) - 0.7)", "label": "diode current"}]}
```

## The diode family and what it's for

- **Rectifier** - turns AC into DC (half-wave, full-wave bridge).
- **Zener** - conducts in *reverse* at a precise voltage -> simple voltage
  reference/regulator.
- **LED** - emits light when forward biased; **photodiode** does the reverse.
- **Schottky** - low drop, very fast -> switching supplies.

```matlab
Vt = 0.026; Is = 1e-12;
V  = linspace(0, 0.8, 200);
I  = Is*(exp(V/Vt) - 1);          % Shockley equation (amps)
```

```python
import numpy as np
Vt, Is = 0.026, 1e-12
V = np.linspace(0, 0.8, 200)
I = Is*(np.exp(V/Vt) - 1)          # Shockley equation
```

> **Practical insight:** the exponential means diode current is *exquisitely*
> sensitive to voltage and temperature ($V_T$ scales with absolute temperature).
> Never drive a diode/LED from a voltage source alone - use a **series resistor**
> to set the current.

**Next:** the amplifying switch - transistors.
