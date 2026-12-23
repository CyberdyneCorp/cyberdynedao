# Voltage & reactive-power control

Frequency is a system-wide quantity, but **voltage is local** - it sags where
load is heavy and rises where it is light. Holding every bus near 1.0 pu is a
constant balancing act, and the lever is **reactive power** $Q$.

## Why reactive power moves voltage

Transmission lines are mostly **inductive**. Pushing reactive power $Q$ through a
reactance $X$ causes a voltage drop roughly $\Delta V \approx \frac{QX}{V}$. So:

- A heavily loaded line **consumes** reactive power and the receiving voltage
  **sags**.
- Injecting reactive power locally **props the voltage back up**.

Slide the line reactance and watch how reactive flow drops the voltage:

```plot
{"title": "Voltage drop vs reactive power flow (slide line reactance X)", "xLabel": "reactive power Q (pu)", "yLabel": "voltage drop (pu)", "xRange": [0, 1], "yRange": [0, 0.4], "grid": true, "controls": [{"name": "X", "range": [0.1, 0.5], "value": 0.3, "label": "line reactance X (pu)"}], "functions": [{"expr": "X*x", "label": "delta V ~ Q X / V (V~1)"}]}
```

## The reactive toolkit

| Device | Supplies / absorbs Q | Notes |
|--------|----------------------|-------|
| Shunt **capacitor** bank | supplies Q (boosts V) | cheap, switched in steps |
| Shunt **reactor** | absorbs Q (lowers V) | for lightly loaded long lines |
| **Synchronous condenser** | both, smoothly | a spinning machine, adds inertia |
| Generator excitation (AVR) | both, fast | first line of defense |
| **SVC / STATCOM** (FACTS) | both, very fast | power-electronic, Advanced course |

**Shunt compensation** - parking capacitors near the load - is the everyday fix:
it supplies $Q$ right where it is needed so it does not have to travel the line.

```mermaid
flowchart LR
  GEN["generator (AVR)"] --> LINE["line: drops V under Q load"]
  LINE --> BUS(("load bus"))
  CAP["shunt capacitor"] --> BUS
  BUS --> LOAD["heavy load"]
```

## The danger: voltage collapse

If a stressed grid runs out of reactive reserve, voltage can fall in a runaway
spiral - **voltage collapse** - because lower voltage forces more current, which
drops voltage further. This was a key factor in several major blackouts, which is
why operators watch reactive margins as closely as megawatts.

## Real-world example

Utilities switch capacitor banks on as the afternoon air-conditioning load builds
and switch them off at night. Long EHV lines get **shunt reactors** at the ends to
soak up the line's own charging reactive power and stop the Ferranti voltage rise.

```matlab
X = 0.3; Q = 0.6; V = 1.0;
dV = Q*X/V;                        % approximate voltage drop (pu)
Qc = 0.4;                          % shunt capacitor support to recover V
```

```python
X = 0.3; Q = 0.6; V = 1.0
dV = Q*X/V                         # approximate voltage drop (pu)
Qc = 0.4                           # shunt capacitor support to recover V
```

**Next:** put it together - build Ybus and compute a fault current in code.
