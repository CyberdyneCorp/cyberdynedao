# Storage tanks and vessels

Not everything is under high pressure. Plants hold feedstocks, products
and intermediates in **storage tanks and vessels**, and the right design
depends mostly on the **vapour pressure** of what is stored and the
pressure it must hold.

The main categories:

- **Atmospheric storage tanks** - large, flat-bottomed, essentially at
  ambient pressure. Designed to **API 650** (welded steel tanks). For
  volatile liquids a **floating roof** (external or internal) rides on the
  liquid surface to cut evaporation and breathing losses; for less
  volatile liquids a **fixed cone roof** is enough.
- **Low-pressure tanks** - hold a few tens of kPa of gauge pressure,
  designed to **API 620**.
- **Pressure storage** - for liquefied gases (LPG, ammonia) held under
  their own vapour pressure, you use **pressure vessels**: horizontal
  **bullets** or spherical tanks, designed to ASME VIII (the previous
  vessel lesson).

Two things dominate storage design beyond just holding the liquid:

- **Venting and breathing.** A fixed-roof tank breathes as it fills,
  empties, and as day and night change the temperature. It must be vented
  so it neither bursts on overpressure nor collapses under vacuum - sized
  to **API 2000**. Under-sizing vents is a classic cause of tank failure.
- **Containment.** Tanks sit inside a **dike or bund** sized to hold the
  contents of the largest tank (often 110 percent) so a leak does not
  spread.

Sizing the tank itself is mostly geometry, plus a shell that carries the
hydrostatic head of the stored liquid:

```text
Tank volume and shell thickness (API 650 one-foot method idea):

  Volume:  V = pi/4 * D^2 * H         (cylindrical tank)

  Shell (hoop stress from liquid head at the bottom course):
     t = rho * g * H * D / (2 * S * E)  + corrosion allowance

Worked example:
  Store 2000 m3 of a liquid, choose D = 15 m
     H = V / (pi/4 * D^2) = 2000 / (0.785 * 225) = 11.3 m
  Bottom-course thickness (rho = 900 kg/m3, S = 160 MPa, E = 0.85):
     t = 900 * 9.81 * 11.3 * 15 / (2 * 160e6 * 0.85)
       = 1.497e6 / 2.72e8 = 0.0055 m = 5.5 mm  + corrosion allowance
```

```mermaid
graph TD
    FLUID["What is stored and its vapour pressure"] --> TYPE{"Pressure needed"}
    TYPE -->|"atmospheric"| API650["API 650 flat bottom tank"]
    TYPE -->|"low pressure"| API620["API 620 tank"]
    TYPE -->|"liquefied gas"| VESSEL["ASME pressure vessel bullet or sphere"]
    API650 --> ROOF["Fixed or floating roof for losses"]
    API650 --> VENT["Vent sizing API 2000 and bund"]
```

Remember: match the tank type to the vapour pressure, protect it with
correctly sized venting, and contain a spill with a bund.
