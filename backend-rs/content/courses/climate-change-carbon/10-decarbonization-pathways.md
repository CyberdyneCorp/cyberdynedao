# Decarbonization pathways

An inventory tells you where the emissions are; a **decarbonization
pathway** is the ordered set of actions that drives them to **net zero** -
the point where any residual emissions are balanced by permanent removals.
The scientific anchor is the **carbon budget**: the cumulative CO2 we can
still emit for a given temperature limit. Roughly, for a two-in-three
chance of staying under 1.5 C the world had about **500 Gt CO2** left from
the early 2020s, and at about 40 Gt CO2/year that is little more than a
decade.

The engineering levers, in the order teams usually apply them:

- **Efficiency and demand reduction** - use less energy for the same
  service (insulation, process heat recovery, right-sizing). The cheapest
  tonne is the one you never emit.
- **Electrify and switch fuels** - replace combustion with electric heat
  pumps, electric vehicles and electric process heat.
- **Clean the electricity** - decarbonize the grid with wind, solar,
  hydro and nuclear so that electrification actually cuts emissions.
- **Green fuels and feedstocks** - hydrogen, biomass and synthetic fuels
  for what cannot be electrified (aviation, steel, cement).
- **Carbon removal** - for the residual few percent that cannot be
  eliminated: afforestation, soil carbon, and engineered capture (BECCS,
  direct air capture).

A simple decomposition, the **Kaya identity**, shows the four dials that
set energy CO2:

```text
CO2 = Population x (GDP / Population) x (Energy / GDP) x (CO2 / Energy)
       people      affluence           energy intensity   carbon intensity

To cut CO2 while population and GDP per person keep rising, the last two
terms must fall fast:
  - Energy intensity  (Energy / GDP)  -> efficiency
  - Carbon intensity  (CO2 / Energy)  -> clean energy

Required annual improvement to halve emissions in 10 years:
  0.5^(1/10) - 1 = about -6.7 percent per year
```

A **marginal abatement cost curve (MACC)** ranks measures from cheapest
(often negative-cost efficiency) to most expensive, guiding where to
spend first.

```mermaid
graph LR
    MEASURE["Efficiency and demand cut"] --> ELEC["Electrify and switch fuels"]
    ELEC --> CLEAN["Decarbonize the grid"]
    CLEAN --> GREEN["Green fuels for hard sectors"]
    GREEN --> RESID["Residual emissions"]
    RESID --> REMOVE["Carbon removal to net zero"]
```

Remember: efficiency first, then electrify onto a clean grid, then green
fuels for what is left, and only then removals for the unavoidable
residual - all governed by a shrinking carbon budget.
