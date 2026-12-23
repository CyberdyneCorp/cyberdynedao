# Mobile source emissions

Vehicles are the dominant source of urban NOx, CO, and much of the VOC
and fine-particle burden. The pollutants come from the combustion
chemistry itself: **CO** and **unburned hydrocarbons (HC)** from
incomplete combustion, **NOx** from nitrogen fixed at high flame
temperatures, and **PM** especially from diesel engines.

The central control on gasoline engines is the **three-way catalytic
converter**, which does three jobs at once - only if the air-fuel mixture
is held near the **stoichiometric** point by an oxygen sensor and
closed-loop fuel control:

```text
Three-way catalyst reactions:
  Oxidation:   2 CO  + O2    -> 2 CO2
               HC    + O2    -> CO2 + H2O
  Reduction:   2 NO  + 2 CO  -> N2 + 2 CO2

Stoichiometric air-fuel ratio for gasoline ~ 14.7 : 1 (by mass)
The lambda sensor keeps the mixture at lambda = 1 so the catalyst can
oxidize CO and HC while reducing NOx simultaneously.
```

Diesel engines run lean, so they need different aftertreatment: a
**diesel particulate filter (DPF)** to trap soot and **selective catalytic
reduction (SCR)** injecting urea (AdBlue) to convert NOx to nitrogen:

```text
SCR reaction (urea provides ammonia):
  4 NO + 4 NH3 + O2 -> 4 N2 + 6 H2O
```

Standards tighten over generations - **Euro 1 through Euro 6/7** in Europe
and **PROCONVE (L and P phases)** in Brazil - and are verified on
standardized **drive cycles** (WLTP, real-driving emissions). Fuel quality
(low sulfur, ethanol blends) and fleet electrification cut the burden
further.

```mermaid
graph LR
    ENG["Engine combustion"] --> RAW["Raw CO HC NOx PM"]
    RAW --> TWC["Three way catalyst gasoline"]
    RAW --> DPF["Particulate filter diesel"]
    DPF --> SCR["SCR urea reduces NOx"]
    TWC --> TAIL["Tailpipe within standard"]
    SCR --> TAIL
```

Remember: gasoline control hinges on holding stoichiometry so a three-way
catalyst works; diesel needs a filter for soot plus SCR for NOx. Standards
and drive cycles enforce it, and cleaner fuels plus electrification shrink
the source.
