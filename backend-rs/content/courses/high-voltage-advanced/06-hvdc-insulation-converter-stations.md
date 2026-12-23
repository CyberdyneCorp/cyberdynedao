# HVDC insulation & converter stations

**HVDC** transmits bulk power as direct current, avoiding AC's reactive charging
current (which makes long lines and especially **submarine cables** impractical
beyond a few tens of km) and allowing power flow between **asynchronous** grids.
A **converter station** at each end rectifies AC to DC and inverts it back, using
**thyristor (LCC)** or modern **voltage-source (VSC / MMC)** converters.

DC stress is physically different from AC and changes insulation design:

- Under AC the field follows the **permittivity** $\varepsilon$; under DC it
  follows the **conductivity** $\sigma$, which depends strongly on temperature.
- A loaded cable is **hotter at the conductor**, so its conductivity gradient can
  **invert** the field — pushing the peak stress toward the *outer* screen, the
  opposite of the AC case.
- **Space charge** injected into the dielectric accumulates and distorts the field
  further, and **polarity reversals** (in LCC links) momentarily double the
  stress.

These effects mean HVDC cables use specially formulated polymers and are qualified
with **long-duration DC and polarity-reversal tests**. The converter station is a
dense HV environment of valves, transformers, smoothing reactors, filters and DC
switchyard:

```mermaid
flowchart LR
  AC["AC grid"] --> CT["converter transformer"]
  CT --> VALVE["thyristor / VSC valves"]
  VALVE --> DCF["smoothing reactor + DC filter"]
  DCF --> POLE["DC pole (±kV)"]
  POLE --> LINE["HVDC line / cable"]
```

The valves, transformers and DC bushings all sit at full pole voltage, so
clearances, grading and PD control inside the hall are as demanding as anywhere in
HV engineering.

**Next:** the insulation of the apparatus itself.
