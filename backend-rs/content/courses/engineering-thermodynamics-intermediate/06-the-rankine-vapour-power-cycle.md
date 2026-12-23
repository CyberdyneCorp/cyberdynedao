
# The Rankine vapour power cycle

The **Rankine cycle** is how most of the world makes electricity (coal, nuclear,
solar-thermal, combined-cycle bottoming). Water is the working fluid; it changes
phase, which keeps the pump cheap (pumping liquid costs far less than compressing
vapour).

```mermaid
flowchart LR
  P[Pump] -->|2| B[Boiler]
  B -->|3| T[Turbine]
  T -->|4| C[Condenser]
  C -->|1| P
  B -. Qin .-> B
  C -. Qout .-> C
  T -. Wt .-> T
```

Four ideal processes (numbering 1->2->3->4):

1. **1->2 Pump (isentropic):** $w_p = h_2 - h_1 \approx v_1(p_2 - p_1)$.
2. **2->3 Boiler (isobaric):** $q_{in} = h_3 - h_2$.
3. **3->4 Turbine (isentropic):** $w_t = h_3 - h_4$.
4. **4->1 Condenser (isobaric):** $q_{out} = h_4 - h_1$.

Thermal efficiency:

$$\eta = \frac{w_t - w_p}{q_{in}} = 1 - \frac{q_{out}}{q_{in}}$$

Raising boiler pressure/temperature or lowering condenser pressure all raise
$\eta$ - the same Carnot intuition. Efficiency climbs with mean boiler pressure:

```plot
{"title": "Rankine efficiency trend vs boiler pressure", "xLabel": "boiler pressure (MPa)", "yLabel": "thermal efficiency", "xRange": [2, 20], "yRange": [0.3, 0.5], "grid": true, "functions": [{"expr": "0.30+0.05*log(x)", "label": "η rises with log(p)", "color": "#16a34a"}]}
```

```python
# Ideal Rankine (illustrative property values, kJ/kg)
h1, h2 = 191.8, 200.0      # condenser exit (sat liq), pump exit
h3, h4 = 3450.0, 2360.0    # boiler exit, turbine exit
wt, wp = h3 - h4, h2 - h1
qin = h3 - h2
print(f"eta = {(wt-wp)/qin:.3f}")
```

**Next:** test your grasp of open-system balances, the second law and Rankine.
