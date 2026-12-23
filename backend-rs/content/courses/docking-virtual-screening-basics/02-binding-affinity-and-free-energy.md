
# Binding affinity and free energy

The equilibrium $P + L \rightleftharpoons PL$ is summarised by the **dissociation
constant** $K_d$:

$$K_d = \frac{[P][L]}{[PL]}$$

A *small* $K_d$ means *tight* binding. At a ligand concentration equal to $K_d$,
exactly half the protein is occupied, so $K_d$ has units of concentration (often
nM to µM for useful drugs). $K_d$ connects to free energy through

$$\Delta G_{bind} = R T \ln K_d$$

where $R$ is the gas constant and $T$ the temperature. Because of the logarithm,
each factor-of-ten improvement in $K_d$ is worth only about $1.4\,\text{kcal/mol}$
at room temperature — which is roughly one good hydrogen bond.

```plot
{"title": "Fraction bound for a tight vs weak binder", "xLabel": "ligand [L] (uM)", "yLabel": "fraction bound", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+0.5)", "label": "tight (Kd=0.5)", "color": "#16a34a"}, {"expr": "x/(x+4)", "label": "weak (Kd=4)", "color": "#dc2626"}]}
```

For inhibitors that compete with a substrate, experiments often report an **IC50**
(the concentration giving 50% inhibition) or a $K_i$. These are related but not
identical: IC50 depends on assay conditions, whereas $K_i$ and $K_d$ are intrinsic
constants. The goal of a scoring function (later) is to **estimate $\Delta G_{bind}$
from a structure alone**.

```mermaid
flowchart LR
  KD["Kd (concentration)"] --> DG["ΔG = RT ln Kd"]
  DG --> RANK["Rank ligands\nby predicted ΔG"]
```

**Next:** the binding site — where on the protein this all happens.
