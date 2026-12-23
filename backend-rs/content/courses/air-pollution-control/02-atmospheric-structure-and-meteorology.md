# Atmospheric structure and meteorology

Pollution behaves according to *where* in the atmosphere it lives and
*how* the air moves. The atmosphere is layered by its **temperature
profile**:

- **Troposphere** (surface to about 10-15 km) - where weather and almost
  all air pollution occur; temperature normally falls with height.
- **Stratosphere** (up to about 50 km) - holds the ozone layer;
  temperature *rises* with height, which suppresses vertical mixing.
- **Mesosphere** and **thermosphere** - higher still, minor for pollution.

The layer that matters most for control is the **atmospheric boundary
layer (ABL)** - the lowest few hundred to a couple thousand metres, where
the surface directly stirs the air. Its depth, the **mixing height**,
sets the volume available to dilute emissions: a shallow mixing height
traps pollutants near the ground.

The key thermodynamic idea is the **dry adiabatic lapse rate** - how fast
a rising parcel of dry air cools as it expands. It is essentially
constant:

```text
Dry adiabatic lapse rate:
  Gamma_d = g / c_p
          = 9.81 (m/s^2) / 1005 (J/kg-K)
          = 0.00976 K/m  ~ 9.8 degC per 1000 m

Compare with the measured environmental lapse rate (ELR):
  ELR > Gamma_d  -> unstable  (parcel keeps rising, good mixing)
  ELR < Gamma_d  -> stable    (parcel sinks back, poor mixing)
  ELR = 0 or < 0 -> inversion (very stable, pollutants trapped)
```

Comparing the measured **environmental lapse rate** with the adiabatic
rate tells you whether the air resists or encourages vertical motion -
the single biggest control on how quickly emissions dilute. Wind speed,
solar heating, and terrain complete the picture.

```mermaid
graph TD
    SUN["Solar heating of surface"] --> ABL["Boundary layer mixing"]
    ABL --> MIX["Mixing height sets dilution volume"]
    LAPSE["Environmental lapse rate"] --> STAB["Stability of the air"]
    STAB --> MIX
    MIX --> CONC["Ground level concentration"]
```

Remember: the atmosphere is the reactor and the diluter. Its temperature
profile and mixing height decide whether a given emission becomes a
nuisance or disperses harmlessly.
