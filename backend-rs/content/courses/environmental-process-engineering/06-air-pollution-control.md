# Air pollution control

Gas streams from combustion and processing carry **particulate matter**
(PM), acid gases like **SOx** and **NOx**, and **volatile organic
compounds** (VOCs). Each pollutant class has a matched control device, and
picking the right one starts with the particle or molecule you must
capture.

For **particulates**:

- **Cyclones** - spin the gas so inertia flings coarse particles to the
  wall. Cheap, but weak on fine PM. Good as a pre-cleaner.
- **Fabric filters (baghouses)** - pass gas through cloth; very high
  efficiency down to fine particles.
- **Electrostatic precipitators (ESPs)** - charge particles and collect
  them on plates; excellent on high volumes of fine PM.

For **gases**:

- **Absorbers (scrubbers)** - dissolve or react the gas into a liquid; a
  limestone scrubber removes SO2 as gypsum (**flue-gas desulfurization**).
- **Adsorbers** - trap VOCs on **activated carbon**.
- **Thermal or catalytic oxidizers** - burn VOCs to CO2 and water.
- **Selective catalytic reduction (SCR)** - converts NOx to N2 with ammonia.

Control devices are rated by **collection efficiency**, and when you put
them in series the penetrations multiply:

```text
Collection efficiency:  eta = 1 - (C_out / C_in)

Series devices - overall penetration is the product of penetrations:
P_total = P1 * P2 = (1 - eta1) * (1 - eta2)
eta_total = 1 - P_total

Cyclone eta1 = 0.70  ->  P1 = 0.30
Baghouse eta2 = 0.99 ->  P2 = 0.01

P_total   = 0.30 * 0.01 = 0.003
eta_total = 1 - 0.003 = 0.997  ->  99.7 percent overall
```

```mermaid
graph LR
    GAS["Dirty flue gas"] --> CYC["Cyclone coarse PM"]
    CYC --> BAG["Baghouse fine PM"]
    BAG --> SCR["Scrubber acid gas"]
    SCR --> OX["Oxidizer or SCR"]
    OX --> STACK["Clean stack gas"]
```

Remember: match the device to the pollutant, use a coarse pre-cleaner
ahead of a fine one, and multiply penetrations to get the overall
efficiency of a train.
