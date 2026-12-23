
# Constraint-based modelling and FBA

Genome-scale metabolic networks have thousands of reactions whose kinetic
constants are mostly unknown, so detailed ODEs are impractical. **Constraint-based
modelling** sidesteps kinetics by assuming a **steady state**: at metabolic
balance, production equals consumption for every internal metabolite, giving the
linear constraint
$$S\,v = 0$$
where $S$ is the **stoichiometric matrix** (rows = metabolites, columns =
reactions) and $v$ is the flux vector. Together with flux bounds
$v_{min} \le v \le v_{max}$, these define a **flux cone** of feasible states.

**Flux-balance analysis (FBA)** uses **linear programming** to find the flux
distribution that maximises an objective — usually **biomass production** — inside
that cone. Tools like COBRApy run FBA on reconstructions such as *E. coli*
iML1515. Variants include **FVA** (flux ranges) and **pFBA** (parsimonious flux).

```mermaid
flowchart LR
  RECON["Genome-scale reconstruction"] --> S["Stoichiometric matrix S"]
  S --> CON["S·v = 0, bounds"]
  CON --> LP["Linear program: max biomass"]
  LP --> FLUX["Optimal flux distribution"]
```

Predicted growth rate rises with nutrient uptake but saturates as another
constraint becomes limiting — a Monod-like dependence:

```plot
{"title": "FBA-predicted growth vs substrate uptake", "xLabel": "substrate uptake flux", "yLabel": "growth rate", "xRange": [0, 20], "yRange": [0, 8], "grid": true, "functions": [{"expr": "8*x/(3+x)", "label": "growth rate", "color": "#16a34a"}]}
```

**Next:** check your understanding of the quantitative core.
