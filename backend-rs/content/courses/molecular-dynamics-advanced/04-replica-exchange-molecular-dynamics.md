
# Replica exchange molecular dynamics

**Replica exchange MD (REMD)**, or parallel tempering, runs many copies of the
system at different temperatures simultaneously. High-temperature replicas cross
barriers easily; periodically, neighbouring replicas attempt to **swap**
configurations with a Metropolis criterion that preserves each ensemble:

$$P_{\text{accept}} = \min\!\left(1,\; \exp\!\big[(\beta_i-\beta_j)(E_i-E_j)\big]\right),$$

where $\beta = 1/k_B T$. Accepted swaps let a low-temperature replica inherit a
barrier-crossing move discovered hotter, dramatically improving sampling of
folding and conformational change. Efficiency requires **overlapping potential
energy distributions** between neighbours, so the temperature ladder is spaced
geometrically and the replica count grows with system size. **Hamiltonian
replica exchange (H-REMD)** swaps along a scaled interaction instead of
temperature, needing fewer replicas.

Acceptance probability falls as the temperature gap widens, which sets the
spacing of the replica ladder:

```plot
{"title": "Swap acceptance vs temperature gap", "xLabel": "temperature gap between replicas (relative)", "yLabel": "acceptance probability", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.6*x)", "label": "P_accept decreases with gap", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  R1["Replica T1 (low)"] -->|"swap?"| R2["Replica T2"]
  R2 -->|"swap?"| R3["Replica T3 (high)"]
  R3 --> CROSS["Hot replica crosses barrier"]
  CROSS --> R1
```

**Next:** extracting meaning from trajectories.
