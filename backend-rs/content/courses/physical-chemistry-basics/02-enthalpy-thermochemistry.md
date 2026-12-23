
# Enthalpy & thermochemistry

Most chemistry happens in open beakers at constant **pressure**, where a
reacting system can expand or contract against the atmosphere. To account for
that expansion work automatically we define **enthalpy**:

$$H = U + pV.$$

At constant pressure the heat released or absorbed equals the enthalpy change:
$q_p = \Delta H$. A reaction with $\Delta H < 0$ is **exothermic** (releases
heat); $\Delta H > 0$ is **endothermic**.

Because $H$ is a state function, **Hess's law** lets us add reaction enthalpies
along any convenient route. Using **standard enthalpies of formation**
$\Delta_f H^\circ$:

$$\Delta_r H^\circ = \sum \nu\,\Delta_f H^\circ(\text{products}) - \sum \nu\,\Delta_f H^\circ(\text{reactants}).$$

The heat actually measured tracks how far the reaction has proceeded (the extent
of reaction). For an exothermic reaction, accumulated heat released grows toward
a plateau as reactants run out:

```plot
{"title": "Cumulative heat released vs extent of reaction", "xLabel": "extent of reaction", "yLabel": "heat released (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "q_p approaches |ΔH|", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  R["Reactants"] -->|"ΔH1 (route A)"| I["Intermediate"]
  I -->|"ΔH2"| P["Products"]
  R -->|"ΔH (route B, direct)"| P
  P -.->|"Hess: ΔH = ΔH1 + ΔH2"| R
```

**Next:** why heat alone does not predict spontaneity — entropy.
