
# Refrigeration and heat pump cycles

Reverse a power cycle and it *moves* heat from cold to hot using work input - a
**vapour-compression refrigeration** cycle, the basis of every fridge, A/C and
heat pump.

```mermaid
flowchart LR
  E[Evaporator, QL in] --> Cmp[Compressor, Win]
  Cmp --> Cnd[Condenser, QH out]
  Cnd --> V[Expansion valve]
  V --> E
```

Four processes: isentropic compression, isobaric condensation (reject $Q_H$),
isenthalpic throttling, isobaric evaporation (absorb $Q_L$). Performance is the
**coefficient of performance**:

$$COP_{ref} = \frac{q_L}{w_{in}} = \frac{h_1 - h_4}{h_2 - h_1}, \qquad COP_{hp} = COP_{ref} + 1$$

COP exceeds 1 because you are *pumping* heat, not making it. The reversible
ceiling is $COP_{ref} = T_L/(T_H - T_L)$ - performance collapses as the
temperature lift grows:

```plot
{"title": "Carnot refrigeration COP vs temperature lift (TL=263 K)", "xLabel": "temperature lift TH - TL (K)", "yLabel": "COP_ref", "xRange": [5, 60], "yRange": [0, 12], "grid": true, "functions": [{"expr": "263/x", "label": "TL/(TH-TL)", "color": "#dc2626"}]}
```

Refrigerant choice (R-134a, R-1234yf, ammonia, CO2) trades off COP, pressures,
flammability and **GWP** (global warming potential) - a live regulatory issue.

```python
# Vapour-compression COP from cycle enthalpies (kJ/kg)
h1, h2 = 244.5, 280.0   # evaporator exit, compressor exit
h3 = 95.5               # condenser exit = h4 (throttle, isenthalpic)
qL, win = h1 - h3, h2 - h1
print(f"COP_ref = {qL/win:.2f}, COP_hp = {qL/win + 1:.2f}")
```

**Next:** measure the *quality* of energy, not just quantity - exergy.
