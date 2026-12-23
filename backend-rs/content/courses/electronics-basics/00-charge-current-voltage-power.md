# Charge, current, voltage & power

Electronics is the controlled movement of **electric charge**. Four quantities
describe everything:

| Quantity | Symbol | Unit | Intuition |
|----------|--------|------|-----------|
| Charge | $Q$ | coulomb (C) | "amount" of electricity |
| Current | $I$ | ampere (A) | charge **flow rate**, $I = dQ/dt$ |
| Voltage | $V$ | volt (V) | energy **per charge**, the "push" |
| Power | $P$ | watt (W) | energy **per time**, $P = VI$ |

A helpful analogy: **voltage** is water pressure, **current** is flow rate, a
**resistor** is a narrow pipe, and **power** is how much work the water does.

## Ohm's law, the cornerstone

For a resistor, current is proportional to voltage:

$$V = I\,R, \qquad P = VI = I^2 R = \frac{V^2}{R}.$$

Drag the resistance and watch the current-vs-voltage line tilt - a steeper line
means *less* resistance:

```plot
{"title": "Ohm's law: current vs voltage (slide R)", "xLabel": "voltage V (V)", "yLabel": "current I (A)", "xRange": [0, 10], "yRange": [0, 2.2], "grid": true, "controls": [{"name": "R", "range": [5, 100], "value": 10, "label": "resistance R (ohm)"}], "functions": [{"expr": "x/R", "label": "I = V / R"}]}
```

## A bit of history

- **1780s - Volta** builds the first battery (the "voltaic pile"), giving steady
  current for the first time.
- **1820s - Ampere and Ohm.** Ampere links current and magnetism; Georg Ohm
  publishes $V = IR$ (1827) - mocked at first, now the first thing every
  engineer learns.
- **1845 - Kirchhoff** states the two circuit laws (next lessons) while still a
  student.

## Same calculation, two languages

```matlab
V = 5; R = 220;
I = V / R;            % 0.0227 A
P = V * I;            % 0.114 W
```

```python
V, R = 5, 220
I = V / R             # 0.0227 A
P = V * I             # 0.114 W
```

**Next:** resistors in series and parallel, and the divider.
