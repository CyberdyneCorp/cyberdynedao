# Pack design: series, parallel & thermal

One cell is ~$3.7\,$V and a few Ah. Real systems need hundreds of volts and tens
of kWh, so you wire many cells into a **pack**. The notation is **xSyP**: $x$
cells in **series**, $y$ in **parallel**.

## Series adds voltage, parallel adds capacity

- **Series** (S): voltages add, capacity (Ah) stays the same.
  $V_{pack} = N_s \times V_{cell}$.
- **Parallel** (P): capacities add, voltage stays the same.
  $Q_{pack} = N_p \times Q_{cell}$.

So total energy scales with the **product**:

$$E_{pack} = N_s\,N_p\,V_{cell}\,Q_{cell}.$$

Slide the parallel count and watch pack energy grow at a fixed series count:

```plot
{"title": "Pack energy vs parallel count, 96S, 3.6 V x 3 Ah cells (slide Np)", "xLabel": "cells in parallel (Np)", "yLabel": "pack energy (kWh)", "xRange": [1, 80], "yRange": [0, 90], "grid": true, "controls": [{"name": "Ns", "range": [48, 120], "value": 96, "label": "cells in series (Ns)"}], "functions": [{"expr": "Ns*x*3.6*3/1000", "label": "pack energy (kWh)"}]}
```

A typical EV pack is roughly **96S** (about $350\,$V) with many cells in
parallel; a power-tool pack might be **5S2P**.

```mermaid
flowchart TB
  subgraph Module
    C1["cell"] --- C2["cell"] --- C3["cell"]
  end
  Module --> NEXT["...repeat in series for voltage..."]
  Module --> PAR["...parallel groups for capacity..."]
  NEXT --> BMS["BMS monitors every series group"]
```

The BMS monitors every **series group** (parallel cells self-balance, so a
"cell" to the BMS is one parallel group).

## Thermal management

Cells like **15-35 C**: too cold and resistance soars (and charging plates
lithium); too hot and they age fast and risk runaway. A pack must move heat in
and out and keep cells **uniform** (a hot corner ages faster and drags the pack
down). Cooling options scale with power:

| Cooling | Where |
|---------|-------|
| Passive (air, mass) | phones, small tools |
| Forced air | e-bikes, early EVs |
| Liquid (cold plates) | modern EVs, fast-charge |
| Refrigerant / immersion | high-performance, grid |

Heat generated is $P = I^2 R_0$ per cell, so high C-rate and high resistance
both push the cooling requirement up:

```plot
{"title": "Pack heat to remove vs current (slide pack resistance)", "xLabel": "pack current (A)", "yLabel": "heat generated (W)", "xRange": [0, 200], "yRange": [0, 4000], "grid": true, "controls": [{"name": "Rpack", "range": [0.02, 0.1], "value": 0.05, "label": "pack resistance (ohm)"}], "functions": [{"expr": "Rpack*x^2", "label": "P = I^2 * Rpack"}]}
```

```matlab
Ns = 96; Np = 50; Vcell = 3.6; Qcell = 3.0;
Vpack = Ns*Vcell;                  % ~346 V
Qpack = Np*Qcell;                  % 150 Ah
Epack = Vpack*Qpack/1000;          % ~51.8 kWh
```

```python
Ns, Np, Vcell, Qcell = 96, 50, 3.6, 3.0
Vpack = Ns*Vcell                   # ~346 V
Qpack = Np*Qcell                   # 150 Ah
Epack = Vpack*Qpack/1000           # ~51.8 kWh
```

> **Practical insight:** thermal uniformity is as important as average
> temperature - a pack is only as good as its hottest, weakest cell. Good packs
> spend real engineering on getting heat out evenly, not just out.

**Next:** put estimation and balancing together in code.
