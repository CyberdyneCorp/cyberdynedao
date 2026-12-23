# Geological hazards and mass movements

The ground itself can be the hazard. **Mass movement** (or mass wasting)
is the downslope movement of rock, soil or debris under gravity -
landslides in the broad sense. They are among the most damaging natural
hazards, and in most cases their causes are understandable and
predictable.

Movements are classified by **material** and by **type of movement**:

- **Falls** - blocks detaching from a steep face and free-falling
  (rockfall).
- **Slides** - a coherent mass moving on a defined surface. **Rotational
  slides** (slumps) move on a curved surface, common in clay; **planar
  slides** move on a flat plane such as a joint or bedding, common in
  rock.
- **Flows** - the material behaves like a fluid: **debris flows** and
  **mudflows**, often triggered by intense rain, which are deadly and
  fast. These cause many fatalities on steep tropical slopes.
- **Creep** - very slow, continuous downslope movement, revealed by bent
  trees and tilted poles.

A slope's stability is summarized by the **Factor of Safety (FoS)** - the
ratio of resisting forces to driving forces:

```text
Factor of Safety:
  FoS = resisting forces / driving forces
      = shear strength available / shear stress required

  FoS > 1   stable (design usually needs 1.3 to 1.5)
  FoS = 1   limiting equilibrium (on the verge)
  FoS < 1   failure

Triggers reduce FoS by either:
  - raising driving force  (steeper cut, added load, earthquake shaking)
  - lowering resistance    (rain raising pore pressure, weathering,
                            toe erosion, vegetation removal)
```

A slope can sit at FoS just above 1 for years, then fail when a heavy
rain raises pore water pressure - the effective-stress link from the last
lesson. Understanding the trigger is the key to prevention: drainage,
regrading, retaining structures, and early-warning monitoring.

```mermaid
graph TD
    GRAV["Gravity on the slope"] --> DRIVE["Driving forces"]
    STR["Shear strength"] --> RESIST["Resisting forces"]
    DRIVE --> FOS["Factor of safety ratio"]
    RESIST --> FOS
    RAIN["Rain raises pore pressure"] --> DRIVE
    TOE["Toe erosion or steep cut"] --> DRIVE
    FOS --> FAIL["Below one means failure"]
```

Remember: mass movement is gravity beating strength. Classify the
movement, quantify the Factor of Safety, and identify the trigger that
tips it below one.
