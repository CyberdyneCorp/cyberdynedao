# Bridges & resistive sensors

Many sensors change their **resistance** with the thing they measure - a strain
gauge stretches, an RTD warms, a thermistor heats. The trouble: the *change* is
often tiny (a strain gauge might shift 0.1%). Measuring a tiny change on top of a
big baseline resistance directly is hopeless. The **Wheatstone bridge** solves
this elegantly.

## The Wheatstone bridge

Four resistors in a diamond, excited by $V_{ex}$. The output is the **difference**
between two voltage dividers:

$$V_{out} = V_{ex}\left(\frac{R_3}{R_3 + R_4} - \frac{R_2}{R_1 + R_2}\right).$$

When all four are equal the bridge is **balanced** and $V_{out} = 0$. Change one
arm by $\Delta R$ and the output departs from zero in proportion - so the bridge
turns a tiny resistance change into a clean differential voltage **starting from
zero**, which you then amplify.

```mermaid
flowchart TB
  EX["Vex"] --> A(("A"))
  EX --> B(("B"))
  A --> R1["R1"] --> OUTL(("out-"))
  OUTL --> R2["R2"] --> G["gnd"]
  B --> R4["R4"] --> OUTR(("out+"))
  OUTR --> R3["R3 (sensor)"] --> G
```

For one varying arm ($R_3 = R + \Delta R$, others $= R$), the output is nearly
linear in the fractional change $x = \Delta R / R$ but bends slightly:

```plot
{"title": "Quarter-bridge output vs fractional resistance change", "xLabel": "fractional change dR/R", "yLabel": "Vout / Vex", "xRange": [-0.1, 0.1], "yRange": [-0.03, 0.03], "grid": true, "functions": [{"expr": "x/(4 + 2*x)", "label": "exact quarter-bridge", "color": "#dc2626"}, {"expr": "x/4", "label": "linear approx (x/4)", "color": "#2563eb"}]}
```

## The resistive sensor family

| Sensor | Measures | Behaviour | Typical use |
|--------|----------|-----------|-------------|
| **Strain gauge** | strain/force | $\Delta R/R = GF \cdot \varepsilon$ | load cells, scales |
| **RTD** (e.g. Pt100) | temperature | nearly linear, positive | precision industrial |
| **Thermistor** (NTC) | temperature | strongly nonlinear, negative | cheap, sensitive |

The **gauge factor** $GF$ (about 2 for metal foil) links strain to resistance
change. A thermistor follows the Steinhart-Hart / beta relation:

$$\frac{1}{T} = \frac{1}{T_0} + \frac{1}{\beta}\ln\!\left(\frac{R}{R_0}\right).$$

The NTC thermistor's strongly curved resistance-vs-temperature is why it needs
**linearization** (you build this in the lab):

```plot
{"title": "NTC thermistor: resistance falls steeply with temperature", "xLabel": "temperature (degC)", "yLabel": "resistance / R25", "xRange": [0, 60], "yRange": [0, 3.5], "grid": true, "functions": [{"expr": "exp(3500*(1/(x+273.15) - 1/298.15))", "label": "R(T)/R25, beta=3500"}]}
```

```matlab
Vex = 5; R = 350; dR = 0.7;       % 0.2% change on a 350 ohm gauge
Vout = Vex*(dR/(2*(2*R+dR)));     % quarter-bridge output
```

```python
Vex, R, dR = 5, 350, 0.7          # 0.2% change on a 350 ohm gauge
Vout = Vex*(dR/(2*(2*R+dR)))      # quarter-bridge output
```

> **Practical insight:** use a **half** or **full** bridge (two or four active
> gauges) when you can - it doubles or quadruples sensitivity *and* cancels
> temperature drift, because all arms drift together.

**Next:** how do we even know a reading is right? Measurement fundamentals.
