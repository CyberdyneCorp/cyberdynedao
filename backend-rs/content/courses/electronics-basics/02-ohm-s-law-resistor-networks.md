# Ohm's law & resistor networks

Real circuits combine many resistors. Two rules collapse them:

- **Series** (same current): $R_{eq} = R_1 + R_2 + \dots$
- **Parallel** (same voltage): $\dfrac{1}{R_{eq}} = \dfrac{1}{R_1} + \dfrac{1}{R_2} + \dots$ (always *smaller* than the smallest).

## The voltage divider - the most-used circuit in electronics

Two series resistors split a voltage in proportion to their resistance:

$$V_{out} = V_{in}\,\frac{R_2}{R_1 + R_2}.$$

```mermaid
flowchart TB
  VIN["Vin"] --> R1["R1"] --> NODE(("Vout"))
  NODE --> R2["R2"] --> GND["ground"]
```

Slide $R_1$ and see how $V_{out}$ (with $V_{in} = 10\,$V) changes as $R_2$ grows:

```plot
{"title": "Voltage divider: Vout = Vin * R2/(R1+R2), Vin=10", "xLabel": "R2 (ohm)", "yLabel": "Vout (V)", "xRange": [0, 100], "yRange": [0, 10], "grid": true, "controls": [{"name": "R1", "range": [10, 100], "value": 50, "label": "R1 (ohm)"}], "functions": [{"expr": "10*x/(R1+x)", "label": "Vout"}]}
```

Dividers set reference voltages, scale sensor signals, and bias transistors. Its
sibling, the **current divider**, splits current between parallel branches.

```matlab
R1 = 1000; R2 = 2000; Vin = 10;
Rser = R1 + R2;                 % series
Rpar = 1/(1/R1 + 1/R2);         % parallel
Vout = Vin * R2/(R1+R2);        % divider -> 6.67 V
```

```python
R1, R2, Vin = 1000, 2000, 10
Rser = R1 + R2
Rpar = 1/(1/R1 + 1/R2)
Vout = Vin * R2/(R1+R2)         # 6.67 V
```

> **Practical insight:** a divider's output sags when you connect a **load** -
> its output impedance is $R_1 \parallel R_2$. Use it for references and signals,
> not to power anything.

**Next:** the two laws that solve *any* circuit - Kirchhoff's.
