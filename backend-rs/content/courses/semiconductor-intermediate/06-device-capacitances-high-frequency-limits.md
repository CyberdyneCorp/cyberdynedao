# Device capacitances & high-frequency limits

A transistor that switched instantly would be magic. Real devices are slowed by
**capacitances** that must be charged and discharged through finite resistance.
Understanding them tells you a device's top speed.

## Where the capacitance comes from

Two sources:

- **Junction (depletion) capacitance** -- a reverse-biased junction is a charged
  depletion region whose width changes with voltage. It **decreases** as reverse
  bias widens the depletion layer:
  $$C_j = \frac{C_{j0}}{\sqrt{1 - V/V_{bi}}}.$$
- **Gate-oxide capacitance** -- the MOS gate is literally a parallel-plate
  capacitor, $C_{ox} = \varepsilon_{ox}/t_{ox}$ per area, plus overlap and
  channel capacitances ($C_{gs}$, $C_{gd}$).

The voltage-dependent junction capacitance is exactly the **varactor** -- a
voltage-tuned capacitor for oscillators and RF tuning. Slide the built-in voltage
and see the curve shape:

```plot
{"title": "Junction capacitance vs reverse bias Cj = Cj0/sqrt(1 - V/Vbi)", "xLabel": "applied voltage V (V), reverse = negative", "yLabel": "Cj / Cj0", "xRange": [-5, 0.5], "yRange": [0, 3], "grid": true, "controls": [{"name": "Vbi", "range": [0.6, 1], "value": 0.8, "label": "built-in potential Vbi (V)"}], "functions": [{"expr": "1/sqrt(1 - x/Vbi)", "label": "Cj/Cj0"}]}
```

## The figures of merit

How fast a device can switch is captured by two frequencies:

- **Transition frequency** $f_T$ -- where the current gain falls to 1. For a BJT
  $f_T = g_m/(2\pi C)$; for a MOSFET $f_T \approx \mu (V_{GS}-V_{th})/(2\pi L^2)$ --
  note the **$1/L^2$**: shorter channels are dramatically faster, the engine of
  Moore's law.
- **Maximum oscillation frequency** $f_{max}$ -- where power gain falls to 1.

```plot
{"title": "Transition frequency fT vs channel length (fT ~ 1/L^2)", "xLabel": "channel length L (relative)", "yLabel": "relative fT", "xRange": [0.2, 2], "yRange": [0, 30], "grid": true, "functions": [{"expr": "1/(x*x)", "label": "fT ~ 1/L^2"}]}
```

## The RC speed limit

A logic gate's delay is roughly $\tau \approx R_{on} C_{load}$: the driving
transistor's on-resistance charging the next gate's input capacitance plus wire
capacitance. Shrinking devices cuts $C$ but interconnect $RC$ grows -- which is
why wires, not transistors, now often set the clock.

## Real-world hook

- **RF transistors and amplifiers** live and die by $f_T$/$f_{max}$ (mobile radios,
  radar, mm-wave 5G).
- **Varactors** tune the local oscillator in every radio and phase-locked loop.
- **Gate charge** $Q_g$ -- the integral of gate capacitance -- sets the driver
  current and switching loss in power converters.

```matlab
Cj0 = 2e-12; Vbi = 0.8; V = -3;
Cj = Cj0 / sqrt(1 - V/Vbi);     % junction cap at -3 V reverse
```

```python
import numpy as np
Cj0, Vbi, V = 2e-12, 0.8, -3
Cj = Cj0 / np.sqrt(1 - V/Vbi)   # junction cap at -3 V reverse
```

**Next:** devices that trade carriers for photons -- optoelectronics.
