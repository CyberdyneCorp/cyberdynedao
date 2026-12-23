
# Heat and the first law for closed systems

**Heat** $Q$ is energy transfer driven by a *temperature difference* - the
disorganised counterpart to work. Like work it is a **path function** ($\delta
Q$), not a property. The **first law of thermodynamics** is conservation of
energy for a closed system:

$$Q - W = \Delta U \qquad \text{or} \qquad \delta Q - \delta W = dU$$

Heat in minus work out equals the rise in **internal energy** $U$ (a property).
For an ideal gas $U$ depends on temperature alone: $\Delta U = m c_v \Delta T$.

```mermaid
flowchart LR
  Q[Heat Q in] --> SYS[Closed system, ΔU]
  SYS --> W[Work W out]
```

Define **enthalpy** $H = U + pV$ to simplify constant-pressure processes:
$Q_p = \Delta H = m c_p \Delta T$. The two specific heats satisfy
**Mayer's relation** $c_p - c_v = R$, and their ratio is $\gamma = c_p/c_v$
($\approx 1.4$ for air).

A constant-pressure heating shows the linear $Q$-$T$ trend:

```plot
{"title": "Constant-pressure heating: Q = m*cp*(T-T1), air", "xLabel": "temperature T (K)", "yLabel": "heat added Q (kJ/kg)", "xRange": [300, 800], "yRange": [0, 520], "grid": true, "functions": [{"expr": "1.005*(x-300)", "label": "cp=1.005 kJ/kg.K", "color": "#dc2626"}]}
```

```python
cv, cp, R = 0.718, 1.005, 0.287  # kJ/kg.K for air
dT = 200.0
print(f"dU = {cv*dT:.1f} kJ/kg,  dH = {cp*dT:.1f} kJ/kg")
```

**Next:** quick check on the language and laws you now command.
