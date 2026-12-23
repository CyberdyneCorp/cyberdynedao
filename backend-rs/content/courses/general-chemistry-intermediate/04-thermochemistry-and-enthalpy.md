
# Thermochemistry and enthalpy

Thermochemistry tracks **heat** in chemical change. At constant pressure the heat
flow equals the **enthalpy change** $\Delta H$. Reactions that release heat are
**exothermic** ($\Delta H < 0$); those that absorb it are **endothermic**
($\Delta H > 0$).

**Hess's law**: enthalpy is a **state function**, so $\Delta H$ for an overall
reaction is the sum of any sequence of steps that add to it. We tabulate
**standard enthalpies of formation** $\Delta H_f°$ and compute:

$$\Delta H°_{rxn} = \sum n\,\Delta H_f°(\text{products}) - \sum n\,\Delta H_f°(\text{reactants})$$

```mermaid
flowchart LR
  REAC["reactants"] -->|path 1| PROD["products"]
  REAC -->|intermediate A| INT["intermediate"]
  INT -->|intermediate B| PROD
  PROD -.->|same total Delta H| REAC
```

Calorimetry measures heat from temperature change: $q = m\,c\,\Delta T$, with
$c$ the specific heat. The heat delivered to a sample rises linearly with the
temperature change you drive:

```plot
{"title": "Calorimetry: heat absorbed vs temperature rise", "xLabel": "temperature change Delta T (K)", "yLabel": "heat q (kJ)", "xRange": [0, 20], "yRange": [0, 10], "grid": true, "functions": [{"expr": "0.42*x", "label": "q = m c Delta T", "color": "#16a34a"}]}
```

Spontaneity also needs **entropy** $S$: the **Gibbs free energy**
$\Delta G = \Delta H - T\,\Delta S$ is negative for spontaneous processes.

**Next:** how fast reactions actually go.
