\
# Ohm's law, power & sign conventions

Three quantities run through every circuit: **voltage** $v$ (volts, the energy
per charge between two points), **current** $i$ (amperes, the rate of charge
flow) and **resistance** $R$ (ohms, $\Omega$). For an ideal resistor they obey
**Ohm's law**:

$$v = R\,i, \qquad i = \frac{v}{R}, \qquad R = \frac{v}{i}.$$

The relationship is linear — double the voltage across a fixed resistor and the
current doubles. Slide the resistance and watch the $i$–$v$ line tilt (a steeper
line means a smaller resistor passing more current per volt):

```plot
{"title": "Ohm's law: current vs voltage for a resistor", "xLabel": "voltage v (V)", "yLabel": "current i (A)", "xRange": [0, 10], "yRange": [0, 5], "controls": [{"name": "R", "range": [2, 20], "value": 4, "label": "resistance R (Ω)"}], "functions": [{"expr": "x/R", "label": "i = v/R", "color": "#2563eb"}], "points": [{"x": 8, "yExpr": "8/R", "label": "operating point", "color": "#dc2626", "size": 7}]}
```

**Power** delivered to (or by) an element is $p = v\,i$. For a resistor this is
always *dissipated* as heat:

$$p = v\,i = i^2 R = \frac{v^2}{R} \;\ge\; 0.$$

**Sign / passive convention.** Define current entering the **+** terminal of an
element. Then $p = vi > 0$ means the element **absorbs** power (a resistor,
always), and $p < 0$ means it **delivers** power (a source). Getting the
reference arrows and polarities consistent is what makes the algebra come out
right.

```mermaid
flowchart LR
  SRC["Voltage source +v-"] -->|"i (into + terminal)"| R["Resistor R absorbs p = i^2 R"]
  R -->|"return path"| SRC
```

**Next:** how voltages and currents combine around a circuit — Kirchhoff's laws.
