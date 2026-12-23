
# First law for control volumes (SFEE)

Most machines are *open*: fluid flows through. The **Steady-Flow Energy Equation
(SFEE)** is the first law written per unit time for a control volume at steady
state ($d/dt = 0$, $\sum \dot m_{in} = \sum \dot m_{out}$):

$$\dot Q - \dot W_s = \sum_{out}\dot m\left(h + \tfrac{V^2}{2} + gz\right) - \sum_{in}\dot m\left(h + \tfrac{V^2}{2} + gz\right)$$

Enthalpy $h$ appears (not $u$) because flow work $pv$ is bundled in. For a single
inlet/outlet, dividing by $\dot m$:

$$q - w_s = (h_2 - h_1) + \tfrac{1}{2}(V_2^2 - V_1^2) + g(z_2 - z_1)$$

```mermaid
flowchart LR
  I["in: h1, V1"] --> D[Device]
  Qd[Q] --> D
  D --> Ws[shaft work Ws]
  D --> O["out: h2, V2"]
```

Device idealisations drop terms:

- **Turbine / pump / compressor:** $w_s = h_1 - h_2$ (adiabatic, KE/PE small).
- **Nozzle:** adiabatic, no shaft work, KE matters: $V_2 = \sqrt{V_1^2 + 2(h_1-h_2)}$.
- **Throttle (valve):** $h_1 = h_2$ (isenthalpic).
- **Heat exchanger:** $\dot Q = \dot m(h_2 - h_1)$, no shaft work.

```python
# Adiabatic steam turbine power, single inlet/outlet
mdot = 20.0        # kg/s
h1, h2 = 3450.0, 2300.0   # kJ/kg (inlet, outlet)
Wdot = mdot * (h1 - h2)
print(f"Turbine power = {Wdot/1000:.2f} MW")
```

**Next:** why energy balance alone cannot tell you which way a process runs.
