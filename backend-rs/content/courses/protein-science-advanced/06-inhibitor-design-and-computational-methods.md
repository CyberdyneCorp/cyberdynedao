
# Inhibitor design and computational methods

Most drugs are **protein inhibitors**. Tight binding is quantified by $K_i$ or
$K_d$ and, for clinical potency, $\mathrm{IC_{50}}$; binding free energy is
$\Delta G = RT \ln K_d$. Designers grow a hit into a lead by adding interactions
(hydrogen bonds, hydrophobic contacts, shape complementarity) while watching
**ligand efficiency** and drug-likeness.

Computation accelerates this. **Molecular docking** poses candidates in a binding
pocket and scores them; **virtual screening** ranks libraries of millions.
**Molecular dynamics** simulates the flexible complex, and rigorous
**free-energy perturbation (FEP)** predicts relative binding affinities within
~1 kcal/mol for congeneric series. Covalent and **PROTAC** strategies extend the
toolkit beyond classical reversible inhibition.

```mermaid
flowchart LR
  LIB["Compound library"] --> DOCK["Docking / virtual screen"]
  DOCK --> HIT["Hits"] --> MD["MD + FEP affinity"]
  MD --> LEAD["Optimised lead"]
```

Inhibition follows a sigmoidal **dose-response** curve; the inflection point is
the $\mathrm{IC_{50}}$, the concentration giving half-maximal inhibition:

```plot
{"title": "Dose-response inhibition curve", "xLabel": "log[inhibitor] (relative)", "yLabel": "fractional inhibition", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "inhibition (IC50 at 5)", "color": "#dc2626"}]}
```

**Next:** intrinsic disorder, condensates and the frontier.
