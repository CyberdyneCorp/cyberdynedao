
# Enhanced sampling methods

Free-energy estimates are only as good as the sampling. Slow motions — sidechain
flips, loop closures, ligand reorientation, water exchange — can be missed in
nanosecond simulations, biasing results. Enhanced-sampling methods accelerate
barrier crossing.

- **Replica exchange (REMD / parallel tempering)** runs copies at different
  temperatures (or $\lambda$ values, "Hamiltonian REMD") and periodically swaps
  them, letting high-temperature replicas cross barriers that low ones cannot.
- **Metadynamics** deposits a history-dependent Gaussian bias along chosen
  **collective variables**, filling free-energy wells so the system escapes and
  the bias reconstructs the free-energy surface.
- **Umbrella sampling** restrains a CV to overlapping windows and recombines them
  with WHAM to recover the potential of mean force.

```mermaid
flowchart LR
  CV["Choose collective variable(s)"] --> M["Add bias (metadynamics) or windows (umbrella)"]
  M --> S["Enhanced barrier crossing"]
  S --> PMF["Reconstruct free-energy surface / PMF"]
```

Metadynamics progressively flattens the underlying free-energy landscape as bias
accumulates:

```plot
{"title": "Underlying free-energy surface along a collective variable", "xLabel": "collective variable", "yLabel": "free energy (kcal/mol)", "xRange": [0, 10], "yRange": [0, 6], "grid": true, "functions": [{"expr": "3*(1+cos(x))*exp(-0.15*x)+0.5", "label": "double-well FES", "color": "#2563eb"}]}
```

Combining enhanced sampling with alchemy (e.g. $\lambda$-REMD FEP) is now routine
for difficult targets.

**Next:** machine learning for affinity prediction.
