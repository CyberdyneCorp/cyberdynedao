# Sorption and partitioning between phases

A contaminant released to the environment does not stay in one phase. It
distributes itself among **water, air, solids, and living tissue** according
to a set of **partition coefficients**. Predicting where a chemical ends up
- and therefore who is exposed - is largely a matter of these ratios.

The central quantities:

- **Kow (octanol-water partition coefficient)** - the ratio of a chemical's
  concentration in octanol to water. High Kow (reported as log Kow) means
  the chemical is **hydrophobic**: it prefers organic matter, sorbs to
  soils and sediments, and **bioaccumulates** in fat.
- **Koc (organic-carbon partition coefficient)** - how strongly a chemical
  sorbs to the organic carbon in soil or sediment. For neutral organics,
  Koc correlates closely with Kow.
- **KH (Henry's law constant)** - the ratio of a chemical's tendency to be
  in air versus water. High KH means it **volatilises** readily.

The soil-water distribution follows the **linear sorption isotherm** and
its **retardation** of transport:

```text
Kd = Koc * foc            (soil-water distribution coefficient, L/kg)
   foc = fraction of organic carbon in the soil (e.g. 0.01 = 1 percent)

Sorbed concentration:  Cs = Kd * Cw

Retardation factor (how much slower the plume moves than the water):
  R = 1 + (rho_b / theta) * Kd
    rho_b = soil bulk density (kg/L), theta = porosity

Worked example - atrazine, Koc = 100 L/kg, soil foc = 0.01:
  Kd = 100 * 0.01 = 1.0 L/kg
  with rho_b = 1.6 kg/L and theta = 0.4:
  R = 1 + (1.6/0.4)*1.0 = 1 + 4.0 = 5.0
  -> the contaminant front travels 5x slower than groundwater.
```

Henry's law links the water and air phases:

```text
C_air = KH * C_water        (KH dimensionless, air over water)
```

A high log Kow flags the compounds that biomagnify up the food chain (DDT,
PCBs, dioxins); a high KH flags the ones that escape to the atmosphere
(many solvents). US EPA fate models and tools like EPI Suite are built
directly on these partition coefficients.

```mermaid
graph TD
    RELEASE["Chemical released"] --> WATER["Dissolved in water"]
    WATER --> AIR["Volatilises high Henry constant"]
    WATER --> SOIL["Sorbs to organic carbon high Koc"]
    SOIL --> RETARD["Retards plume transport"]
    WATER --> BIO["Bioaccumulates high log Kow"]
    BIO --> FOOD["Biomagnifies up the food chain"]
```

Remember: Kow, Koc and Henry's constant decide the split between water,
solids, air and tissue - and the retardation factor turns Kd into how fast
a plume actually moves.
