
# Reaction mechanisms & rate-determining steps

A balanced equation is a summary; the **mechanism** is the sequence of
**elementary steps** that actually occur. Each elementary step has a
molecularity (unimolecular, bimolecular) and a rate law read directly from its
stoichiometry. The overall observed rate law must be *derived* from the
mechanism and matched to experiment.

The **rate-determining step (RDS)** is the slowest elementary step; it acts as a
bottleneck that controls the overall rate. Two common tools simplify the
algebra: the **steady-state approximation** (net rate of change of a reactive
intermediate is approximately zero) and the **pre-equilibrium approximation**
(a fast reversible step stays near equilibrium). For an enzyme reaction the
Michaelis–Menten mechanism yields the saturating rate law
$v = V_{max}[S]/(K_m + [S])$:

```plot
{"title": "Michaelis–Menten rate vs substrate concentration", "xLabel": "[S] (relative)", "yLabel": "rate v (relative)", "xRange": [0, 12], "yRange": [0, 8], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  R["Reactants"] -->|"fast"| INT["Intermediate"]
  INT -->|"slow (RDS)"| P["Products"]
  INT -.->|"steady state: d[INT]/dt ≈ 0"| INT
```

**Next:** chemistry driven by electron flow — electrochemistry.
