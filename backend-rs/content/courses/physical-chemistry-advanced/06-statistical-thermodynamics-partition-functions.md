
# Statistical thermodynamics & partition functions

**Statistical thermodynamics** derives macroscopic properties from molecular
energy levels. The central quantity is the **partition function** — for a
canonical ensemble of $N$ particles,

$$Q = \sum_i g_i\, e^{-\varepsilon_i / k_B T},$$

which counts the thermally accessible states. Every thermodynamic property
follows from $Q$ (or its molecular factor $q = q_{\text{trans}} q_{\text{rot}}
q_{\text{vib}} q_{\text{elec}}$):

$$U = k_B T^2 \left(\frac{\partial \ln Q}{\partial T}\right)_V, \qquad
S = k_B \ln Q + \frac{U}{T}, \qquad A = -k_B T \ln Q.$$

This is how computational chemistry converts a vibrational frequency calculation
into entropies, heat capacities and free energies of reaction at any
temperature. The molecular partition function *grows* with temperature as more
states become accessible — illustrated by a saturating, then rising count:

```plot
{"title": "Thermally accessible states vs temperature (illustrative)", "xLabel": "temperature T (relative)", "yLabel": "partition function q (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "exp(0.2*x)", "label": "q grows with T", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  LEV["Quantum energy levels (from QM)"] --> Q["Partition function q(T)"]
  Q --> THERMO["U, S, A, Cv, G via derivatives of ln Q"]
  THERMO --> RXN["Reaction thermodynamics at any T"]
```

**Next:** probing those levels experimentally — spectroscopy.
