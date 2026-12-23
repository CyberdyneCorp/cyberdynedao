# Electrochemical fundamentals

A battery stores energy in **chemical bonds** and releases it as **electric
current** through a controlled chemical reaction. Every cell has three parts:

| Part | Role | Example (Li-ion) |
|------|------|------------------|
| **Anode** (negative) | gives up electrons (oxidation) on discharge | graphite |
| **Cathode** (positive) | accepts electrons (reduction) on discharge | lithium metal oxide |
| **Electrolyte** | carries **ions** internally, blocks electrons | lithium salt in solvent |

The reaction is **redox** (reduction-oxidation): electrons leave the anode,
travel through your **external circuit** (doing useful work), and arrive at the
cathode, while ions shuffle through the electrolyte to keep charge balanced.

```mermaid
flowchart LR
  ANODE["anode (-) oxidation"] -->|electrons through load| LOAD["external load"]
  LOAD --> CATHODE["cathode (+) reduction"]
  ANODE -->|ions through electrolyte| CATHODE
```

## Voltage: the push per charge

The **cell voltage** comes from the difference in chemical potential between the
two electrodes. The thermodynamic ceiling is the **Nernst equation**, but the
takeaway is simple: each chemistry has a characteristic voltage. A single Li-ion
cell sits near $3.7\,$V nominal; lead-acid near $2.0\,$V; NiMH near $1.2\,$V.

## Capacity: how much charge

**Capacity** $Q$ is the total charge a cell can deliver, measured in
**amp-hours** (Ah). Energy is capacity times voltage:

$$E = Q \, V_{nom}, \qquad [\text{Wh}] = [\text{Ah}] \times [\text{V}].$$

A $3.2\,$Ah cell at $3.7\,$V stores about $11.8\,$Wh - run it at $1\,$A and it
lasts roughly $3.2$ hours (ideally). Energy scales linearly with capacity:

```plot
{"title": "Stored energy vs cell capacity (slide nominal voltage)", "xLabel": "capacity Q (Ah)", "yLabel": "energy (Wh)", "xRange": [0, 5], "yRange": [0, 20], "grid": true, "controls": [{"name": "Vnom", "range": [1.2, 3.7], "value": 3.7, "label": "nominal voltage (V)"}], "functions": [{"expr": "Vnom*x", "label": "E = Q * Vnom"}]}
```

## Where you meet it

- A **smartphone** cell: ~$3.7\,$V, $3$-$5\,$Ah, ~$15\,$Wh.
- An **EV** pack: hundreds of cells in series and parallel, ~$400\,$V,
  $60$-$100\,$kWh.
- A **grid** battery: thousands of modules, megawatt-hours.

```matlab
Q = 3.2; Vnom = 3.7;          % amp-hours, volts
E = Q * Vnom;                 % 11.84 Wh
runtime = Q / 1.0;            % hours at 1 A (ideal) -> 3.2 h
```

```python
Q, Vnom = 3.2, 3.7            # amp-hours, volts
E = Q * Vnom                  # 11.84 Wh
runtime = Q / 1.0             # hours at 1 A (ideal) -> 3.2 h
```

> **Practical insight:** Ah is charge, Wh is energy. Two cells with the same Ah
> but different voltages store different energy - always compare in Wh.

**Next:** the chemistries that turn this into real products.
