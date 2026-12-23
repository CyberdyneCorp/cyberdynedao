
# Folding thermodynamics and stability

A small protein often folds as a **two-state** system: only folded (N) and
unfolded (U) states are appreciably populated. The equilibrium $\mathrm{N}
\rightleftharpoons \mathrm{U}$ has constant $K = [\mathrm{U}]/[\mathrm{N}]$ and
free energy $\Delta G = -RT \ln K$. The fraction unfolded is the sigmoid
$$f_U = \frac{K}{1+K} = \frac{1}{1+e^{\Delta G / RT}}.$$

Adding a chemical denaturant (urea, guanidinium) makes $\Delta G$ fall roughly
linearly with concentration, $\Delta G = \Delta G_{H_2O} - m[\text{denaturant}]$,
where the **$m$-value** reflects the surface area newly exposed on unfolding.
Where $f_U = 0.5$ defines the midpoint $C_m$. Thermal melts give the analogous
melting temperature $T_m$. Because folding buries enthalpy and entropy that vary
with temperature, $\Delta G(T)$ is a downward parabola (cold and heat
denaturation), governed by the heat-capacity change $\Delta C_p$.

```mermaid
flowchart LR
  N["Folded N"] -->|denaturant or heat| U["Unfolded U"]
  U --> K["K = [U]/[N]"]
  K --> DG["ΔG = -RT ln K"]
  DG --> CURVE["Sigmoidal denaturation curve"]
  CURVE --> CM["Midpoint Cm / Tm gives stability"]
```

The unfolding transition is a sharp sigmoid against denaturant concentration:

```plot
{"title": "Fraction unfolded vs denaturant", "xLabel": "denaturant (M)", "yLabel": "fraction unfolded f_U", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "two-state unfolding", "color": "#2563eb"}]}
```

**Next:** the folding energy landscape and kinetics.
