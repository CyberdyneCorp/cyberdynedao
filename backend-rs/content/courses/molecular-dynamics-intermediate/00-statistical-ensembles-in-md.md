
# Statistical ensembles in MD

A single trajectory samples a **statistical ensemble** — the set of microstates
consistent with fixed macroscopic constraints. Plain Newtonian MD conserves
energy, so it naturally samples the **microcanonical (NVE)** ensemble: fixed
particle number $N$, volume $V$, and total energy $E$. But experiments are
usually at fixed temperature and pressure, so we want other ensembles:

- **NVT (canonical):** fixed $N,V,T$ — couple to a thermostat.
- **NPT (isothermal-isobaric):** fixed $N,P,T$ — add a barostat.
- **muVT (grand canonical):** fixed chemical potential, exchange particles.

The **ergodic hypothesis** justifies replacing an ensemble average over many
microstates with a **time average** over one long trajectory:

$$\langle A \rangle = \lim_{t\to\infty}\frac{1}{t}\int_0^t A(\tau)\,d\tau.$$

Properties fluctuate around their mean; fluctuations themselves carry physics —
e.g. energy fluctuations in NVT give the heat capacity.

A measured observable converges to its ensemble mean as the average lengthens:

```plot
{"title": "Running average converging to the ensemble mean", "xLabel": "simulation time (ns)", "yLabel": "running average of A", "xRange": [0.2, 10], "yRange": [0, 4], "grid": true, "functions": [{"expr": "3 - 2*exp(-0.5*x)", "label": "running mean -> <A>", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  NVE["NVE: fix E"] --> NVT["NVT: fix T (thermostat)"]
  NVT --> NPT["NPT: fix P,T (barostat)"]
  NPT --> AVG["Time average = ensemble average (ergodic)"]
```

**Next:** controlling temperature with thermostats.
