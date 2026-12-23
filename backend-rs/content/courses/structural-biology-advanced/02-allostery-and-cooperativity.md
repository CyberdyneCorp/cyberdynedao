
# Allostery and cooperativity

**Allostery** is regulation at a distance: a ligand binding one site changes
activity at another, propagated through the structure. The textbook example is
**haemoglobin**, whose four subunits bind oxygen **cooperatively** — binding at
one site raises the affinity of the others, giving a sigmoidal (S-shaped)
oxygen-binding curve ideal for loading O$_2$ in the lungs and unloading it in
tissues.

Two classic models explain this. In the **MWC (concerted)** model the whole
oligomer flips between a low-affinity **T (tense)** state and a high-affinity **R
(relaxed)** state in unison; ligand binding shifts the equilibrium toward R. In
the **KNF (sequential)** model each subunit changes one at a time. Cooperativity
is quantified by the **Hill coefficient** $n_H$ from the Hill equation
$$\theta = \frac{[L]^{n}}{K_d + [L]^{n}};$$
$n_H > 1$ means positive cooperativity (haemoglobin $\approx 2.8$), while $n_H =
1$ is non-cooperative (myoglobin).

```mermaid
flowchart LR
  L1["Ligand binds one site"] --> CONF["Conformational change"]
  CONF --> TR["T-state <-> R-state shift (MWC)"]
  TR --> COOP["Raised affinity at other sites"]
  COOP --> SIG["Sigmoidal binding curve, n_H > 1"]
```

A Hill curve with $n>1$ is sigmoidal — shallow at low ligand, then sharply
switching — unlike the hyperbolic curve of a non-cooperative binder:

```plot
{"title": "Cooperative (Hill) binding curve", "xLabel": "ligand concentration (relative)", "yLabel": "fractional saturation θ", "xRange": [0, 8], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "Hill, n=2 (cooperative)", "color": "#dc2626"}]}
```

**Next:** conformational dynamics by molecular dynamics.
