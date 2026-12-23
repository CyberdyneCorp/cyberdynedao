# The carbon cycle and radiative forcing

Carbon moves continuously between four great **reservoirs**: the
atmosphere (about 875 Gt C today), the oceans (about 38000 Gt C), land
and vegetation and soils (about 2000 Gt C), and geological stores
(fossil fuels, rocks). The **fluxes** between them - photosynthesis,
respiration, ocean gas exchange - are naturally near-balanced. Human
**fossil-fuel combustion and land-use change** inject roughly 11 Gt C per
year, a small flux against the stocks but enough to raise atmospheric
concentration steadily because the sinks only absorb about half of it.

The atmosphere has climbed from a pre-industrial **280 ppm** of CO2 to
over **420 ppm** today. The climate consequence is measured as
**radiative forcing** - the change in net energy flux at the tropopause,
in W/m2. For CO2 the forcing grows with the **logarithm** of
concentration:

```text
Radiative forcing of CO2 (simplified IPCC expression):

  dF = 5.35 * ln(C / C0)     [W/m2]

  C0 = 280 ppm  (pre-industrial reference)
  C  = 420 ppm  (present-day)

  dF = 5.35 * ln(420 / 280)
     = 5.35 * ln(1.50)
     = 5.35 * 0.405
     = about 2.17 W/m2
```

A positive forcing means the system is gaining energy and must warm to
restore balance. Different gases are compared with **Global Warming
Potential (GWP)** - the integrated forcing of 1 kg of gas over 100 years
relative to 1 kg of CO2. Methane has a GWP-100 of about 28-30; nitrous
oxide about 265. Emissions are summed in **CO2-equivalent (CO2e)** using
these factors.

```mermaid
graph LR
    ATM["Atmosphere carbon store"] --> PS["Photosynthesis uptake"]
    PS --> LAND["Land and biosphere store"]
    LAND --> RESP["Respiration returns carbon"]
    RESP --> ATM
    OCEAN["Ocean store"] --> ATM
    ATM --> OCEAN
    FOSSIL["Fossil fuel burning"] --> ATM
    ATM --> RF["Radiative forcing rises"]
```

Remember: it is the **cumulative** carbon added to the atmosphere, not
any single year, that sets the forcing - and forcing scales with the log
of concentration, so each further doubling adds a similar push.
