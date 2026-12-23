# Pavement evaluation and maintenance

A pavement is an asset that **deteriorates** from the day it opens under
traffic and weather. **Pavement management** is the discipline of
measuring that decline and intervening at the right moment - because
repair gets dramatically more expensive the longer you wait.

## Measuring condition

Two families of measurement:

- **Functional** - how the road serves the user. **Roughness** is the key
  index, reported as **IRI** (International Roughness Index, m/km); rutting
  and skid resistance also count. A common summary is the **PSI/PCI**
  (present serviceability / pavement condition index).
- **Structural** - the load-carrying capacity. Measured
  **non-destructively** with a **Falling Weight Deflectometer (FWD)**,
  which drops a known load and reads the deflection bowl to back-calculate
  layer stiffnesses.

## The deterioration curve - why timing is everything

Condition follows a curve that falls slowly, then steeply. Acting while
the road is still fair is far cheaper than reconstructing after it fails:

```text
Condition (PCI)
 100 |*----____
     |          '*---__            <- preventive seal here is cheap
  70 |                 '*--_
     |                     '*_      <- rehabilitation
  40 |                        '*_
     |                           '*_
  10 |                              '*   <- reconstruction (most costly)
     +----------------------------------> time / traffic

Rule of thumb: money spent keeping a GOOD road good is a fraction
of the cost of rebuilding a FAILED one. Each 1 unit of preventive
maintenance can save several units of later rehabilitation.
```

## The maintenance ladder

Matched to where the road sits on the curve:

- **Preventive maintenance** - seals, thin overlays, crack sealing while
  the road is still good. Cheapest per year of life added.
- **Rehabilitation** - structural overlays, milling and resurfacing, when
  condition has dropped but the base is sound.
- **Reconstruction** - rebuild the structure once it has failed. Most
  costly; the outcome you plan to avoid.

```mermaid
graph LR
    OPEN["Road opens"] --> MEASURE["Measure IRI and FWD"]
    MEASURE --> INDEX["Condition index PCI"]
    INDEX --> GOOD["Good preventive seal"]
    INDEX --> FAIR["Fair rehabilitation"]
    INDEX --> POOR["Poor reconstruction"]
    GOOD --> LIFE["Extends life cheaply"]
```

Remember: measure both function (IRI) and structure (FWD), watch the
deterioration curve, and spend on preventive maintenance early - it is
far cheaper than waiting for reconstruction.
