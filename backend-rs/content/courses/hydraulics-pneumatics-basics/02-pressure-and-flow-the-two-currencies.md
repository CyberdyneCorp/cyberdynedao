
# Pressure and flow: the two currencies

A fluid-power system is governed by two variables. **Pressure** $p$ sets the
**force** an actuator can deliver; **flow rate** $Q$ sets its **speed**. A useful
analogy: pressure is like voltage, flow is like current.

- Cylinder force: $F = p\,A$ (bore area $A$).
- Cylinder speed: $v = Q/A$.
- Motor torque: $T = \dfrac{p\,D}{2\pi}$, speed $n = \dfrac{Q}{D}$ ($D$ = displacement).

A key truth often missed by beginners: **pumps create flow, not pressure**.
Pressure only rises when flow meets a resistance (a load or a restriction). The
**hydraulic power** delivered is the product of the two:

$$P = p\,Q.$$

In consistent SI ($p$ in Pa, $Q$ in m$^3$/s) this is watts; a handy field form is
$P\,[\text{kW}] = p\,[\text{bar}]\times Q\,[\text{L/min}]/600$.

```plot
{"title": "Cylinder speed vs supplied flow (bore area 20 cm^2)", "xLabel": "flow Q (L/min)", "yLabel": "rod speed v (m/s)", "xRange": [0, 60], "yRange": [0, 0.6], "grid": true, "functions": [{"expr": "x/120", "label": "v = Q / A", "color": "#2563eb"}]}
```

```python
p_bar = 150.0          # bar
Q_lpm = 40.0           # L/min
P_kW = p_bar * Q_lpm / 600.0   # field formula for hydraulic power
A = 20e-4              # m^2 (20 cm^2 bore)
F = (p_bar*1e5) * A    # N
v = (Q_lpm/6e4) / A    # m/s
print(f"P = {P_kW:.1f} kW, F = {F/1000:.1f} kN, v = {v:.3f} m/s")
```

**Next:** the building blocks that make up any fluid-power system.
