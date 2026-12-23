# Evaporation and crystallization

**Evaporation** concentrates a solution by boiling off **solvent**
(usually water), leaving a more concentrated liquor - think of thickening
fruit juice or caustic soda. **Crystallization** goes further: keep
removing solvent (or cool the liquor) until the solute exceeds its
**solubility** and forms solid **crystals** you can filter off. Together
they turn a dilute solution into a concentrated product or a pure solid.

Evaporator sizing starts from a **mass and energy balance**. The solute
is conserved, so you know how much water to boil off; the heat to boil it
comes from steam through a heating surface, sized by Q = U*A*dT.

A worked single-effect evaporator balance:

```text
Feed:    F = 10000 kg/h at 10 wt% solids  -> solute = 1000 kg/h
Product: L at 40 wt% solids  -> solute still 1000 kg/h
  L = 1000 / 0.40 = 2500 kg/h
Vapour boiled off:
  V = F - L = 10000 - 2500 = 7500 kg/h of water

Heat duty (latent heat of water ~ 2260 kJ/kg, feed already near boiling):
  Q = V * lambda = 7500/3600 * 2260 = 4710 kW

Heating area with U = 2000 W/m2K and dT = 25 K:
  A = Q / (U * dT) = 4 710 000 / (2000 * 25) = 94 m2
```

To cut steam use, plants run **multiple-effect** evaporators: the vapour
from one effect heats the next at lower pressure, so one kilogram of steam
boils off several kilograms of water. Watch **boiling point elevation**
(concentrated liquor boils hotter) and fouling.

```mermaid
graph LR
    FEED["Dilute feed"] --> EVAP["Evaporator heated by steam"]
    EVAP --> VAP["Water vapour off"]
    EVAP --> CONC["Concentrated liquor"]
    CONC --> CRYST["Cool or concentrate past solubility"]
    CRYST --> XTAL["Crystals form"]
    CRYST --> MOTHER["Mother liquor recycled"]
```

Remember: size an evaporator from a solute balance to get the vapour rate,
then Q = U*A*dT for the area; push past solubility to crystallize, and use
multiple effects to save steam.
