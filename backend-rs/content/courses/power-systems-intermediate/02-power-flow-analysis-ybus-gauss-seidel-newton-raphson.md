# Power flow analysis: Ybus, Gauss-Seidel & Newton-Raphson

The central question of grid operation: given the loads and generation, what is
the **voltage** at every bus and the **power** in every line? This is the
**power-flow** (load-flow) problem.

## The bus admittance matrix Ybus

First we describe the network's connectivity as a matrix. With $N$ buses, $Y_{bus}$
is $N\times N$:

- **Diagonal** $Y_{ii}$ = sum of all admittances connected to bus $i$.
- **Off-diagonal** $Y_{ij}$ = minus the admittance directly between buses $i$ and $j$.

Then nodal analysis (KCL in complex form) gives $\vec{I} = Y_{bus}\,\vec{V}$,
exactly like the resistor-network nodal analysis, but complex and per-unit.

```mermaid
flowchart LR
  B1(("bus 1")) ---|y12| B2(("bus 2"))
  B2 ---|y23| B3(("bus 3"))
  B1 ---|y13| B3
```

## Why it is nonlinear

We do not actually know the currents - we know the **power** $S = P + jQ$ at each
bus, and $S = V I^*$, so the unknown voltage appears as a product with its own
conjugate. The equations are **nonlinear**, so we iterate.

## Bus types

| Bus type | Known | Unknown |
|----------|-------|---------|
| Slack (reference) | $|V|$, angle = 0 | P, Q |
| PV (generator) | P, $|V|$ | Q, angle |
| PQ (load) | P, Q | $|V|$, angle |

## Gauss-Seidel vs Newton-Raphson

- **Gauss-Seidel**: update each bus voltage from the latest values, sweep, repeat.
  Simple, but converges **slowly** (linearly) and struggles on big systems.
- **Newton-Raphson**: linearize with the **Jacobian** and take a Newton step each
  iteration. Converges **quadratically** - typically 3-5 iterations even for
  thousands of buses. It is the industry standard.

The two converge at very different rates - error per iteration:

```plot
{"title": "Convergence: error per iteration (slide the convergence rate)", "xLabel": "iteration", "yLabel": "error (log-ish)", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "rate", "range": [0.3, 0.9], "value": 0.6, "label": "Gauss-Seidel reduction per step"}], "functions": [{"expr": "pow(rate, x)", "label": "Gauss-Seidel (linear)", "color": "#dc2626"}, {"expr": "pow(0.1, pow(2, x) - 1)", "label": "Newton-Raphson (quadratic)", "color": "#16a34a"}]}
```

## Real-world example

Grid operators run power flow continuously in their **EMS** (energy management
system) to check that no line is overloaded and every voltage is in band. The
same tool runs **contingency analysis** - "what if this line trips?" - on hundreds
of cases per minute to keep the grid N-1 secure.

```matlab
% Ybus for a 3-bus network from line admittances y12, y13, y23
y12=1/(0.02+0.06j); y13=1/(0.08+0.24j); y23=1/(0.06+0.18j);
Ybus = [ y12+y13, -y12,     -y13;
        -y12,      y12+y23, -y23;
        -y13,     -y23,      y13+y23 ];
```

```python
import numpy as np
y12 = 1/(0.02+0.06j); y13 = 1/(0.08+0.24j); y23 = 1/(0.06+0.18j)
Ybus = np.array([[ y12+y13, -y12,    -y13],
                 [-y12,      y12+y23, -y23],
                 [-y13,     -y23,      y13+y23]])
```

**Next:** what happens when something goes wrong - faults.
