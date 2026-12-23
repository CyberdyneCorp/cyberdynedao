
# Growth kinetics: Monod and the chemostat

In a closed batch culture growth is transient. A **chemostat** sustains steady
growth by continuously feeding fresh medium and removing culture at the same
**dilution rate** $D = F/V$ (flow over volume). At steady state the specific
growth rate equals the dilution rate, $\mu = D$.

Growth rate depends on the limiting nutrient through the **Monod equation**,
the microbial analogue of Michaelis-Menten:

$$\mu = \mu_{max}\frac{S}{K_s + S},$$

where $K_s$ is the substrate concentration at half-maximal growth. The
saturating hyperbola:

```plot
{"title": "Monod growth kinetics", "xLabel": "[S] (relative to Ks)", "yLabel": "mu (fraction of mu_max)", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "mu = mu_max S/(Ks+S)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  IN["Fresh medium in (F)"] --> VESSEL["Stirred vessel (V), mu = D"]
  VESSEL --> OUT["Culture out (F)"]
  VESSEL --> SS["Steady state: dX/dt = 0"]
```

The **yield coefficient** $Y_{X/S}$ relates biomass made to substrate consumed.
Raising $D$ above $\mu_{max}$ causes **washout**: cells leave faster than they
divide and the culture collapses. The chemostat lets microbiologists hold cells
in a defined physiological state — invaluable for studying metabolism and
evolution.

**Next:** how microbes harvest energy.
