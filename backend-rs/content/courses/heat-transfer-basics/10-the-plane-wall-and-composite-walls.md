
# The plane wall and composite walls

A wall is rarely one material — think brick + insulation + plaster, or a furnace
lining. Each layer is a **conduction resistance**, and layers in series add, just
like electrical resistors. This **thermal-circuit analogy** is the workhorse of
1-D steady conduction.

Define resistances:

$$R_{cond} = \frac{L}{kA}, \qquad R_{conv} = \frac{1}{hA}.$$

For heat flowing from a hot fluid through two solid layers into a cold fluid, the
resistances stack in series and the rate is

$$q = \frac{T_{\infty,1} - T_{\infty,2}}{R_{conv,1} + R_{cond,1} + R_{cond,2} + R_{conv,2}}.$$

The driving "voltage" is the overall temperature difference; the "current" is the
heat rate $q$, the same through every layer in series.

```mermaid
flowchart LR
  Th["T_inf,1 (hot fluid)"] --> Rci["R_conv,1"]
  Rci --> R1["R_cond layer 1"]
  R1 --> R2["R_cond layer 2"]
  R2 --> Rco["R_conv,2"]
  Rco --> Tc["T_inf,2 (cold fluid)"]
```

```python
def series_q(dT, resistances):
    R_total = sum(resistances)
    return dT / R_total          # heat rate through the series stack

# brick (0.1 m, k=0.7) + foam (0.05 m, k=0.03), A=10 m^2, h_in=10, h_out=25
A = 10.0
R = [1/(10*A), 0.1/(0.7*A), 0.05/(0.03*A), 1/(25*A)]
print(f"q = {series_q(20.0, R):.1f} W")  # foam dominates the resistance
```

The temperature drop across each layer is proportional to its resistance — the
insulating foam, despite being thin, carries most of the $\Delta T$.

**Next:** test your understanding of the three modes and the energy balance.
