# Kirchhoff's laws: KCL & KVL

Ohm's law handles one resistor; **Kirchhoff's laws** handle whole networks.
They're just conservation of charge and energy:

- **KCL (Current Law)** - charge can't pile up: the currents **into** any node
  sum to zero. $\sum I_{in} = \sum I_{out}$.
- **KVL (Voltage Law)** - energy is conserved: voltages around any **closed
  loop** sum to zero. $\sum V = 0$.

```mermaid
flowchart LR
  N1(("node A")) -->|I1| N2(("node B"))
  N1 -->|I2| N3(("node C"))
  N2 -->|I3| N3
```

At node A above, KCL says the current in equals $I_1 + I_2$.

## Worked idea: a single loop

A 12 V source drives $R_1 = 1\,$k and $R_2 = 2\,$k in series. KVL around the
loop: $12 = I R_1 + I R_2$, so $I = 12/3000 = 4\,$mA, and the resistor voltages
are $4$ V and $8$ V - which sum back to 12 V, as KVL demands.

## Sign conventions matter

Pick a current direction and a loop direction, then be consistent: a voltage is
a *rise* or a *drop* depending on which way you traverse it. Most circuit-solving
mistakes are sign errors, not algebra.

```matlab
% Single loop: 12V, R1=1k, R2=2k in series
Vs = 12; R1 = 1e3; R2 = 2e3;
I  = Vs/(R1+R2);          % KVL -> 4 mA
V1 = I*R1;  V2 = I*R2;    % 4 V, 8 V  (sum = 12 V)
```

```python
Vs, R1, R2 = 12, 1e3, 2e3
I = Vs/(R1+R2)            # 4 mA
V1, V2 = I*R1, I*R2       # 4 V, 8 V
```

> **Practical insight:** KCL + KVL + Ohm's law are *complete* - they can solve
> any lumped circuit. The methods in the next lesson are just bookkeeping that
> applies them efficiently to big networks.

**Next:** systematic methods - nodal, mesh, and Thevenin.
