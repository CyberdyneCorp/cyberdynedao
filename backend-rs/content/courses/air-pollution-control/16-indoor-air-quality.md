# Indoor air quality

People spend roughly 90 percent of their time indoors, so indoor
concentrations often matter more to actual exposure than outdoor levels.
Indoor air has its own sources: **combustion** (gas stoves, unvented
heaters producing CO and NO2), **building materials and furnishings**
(formaldehyde and other VOCs off-gassing), **biological agents** (mold,
dust mites), **radon** seeping from soil, and **outdoor air brought in**.

The central engineering control is **ventilation** - diluting and removing
indoor pollutants with outdoor air. A simple **steady-state mass balance**
on a well-mixed room gives the indoor concentration:

```text
Well-mixed room mass balance at steady state:

  C_in = C_out + S / (Q_vent)

  C_in  = indoor concentration
  C_out = outdoor (supply) concentration
  S     = indoor emission rate (mass/time)
  Q_vent = ventilation rate (volume/time)

Ventilation is often expressed as air changes per hour:
  ACH = Q_vent / V_room   (room volumes exchanged per hour)
Higher ACH lowers C_in for a given indoor source S.
```

Standards guide the design: **ASHRAE Standard 62.1** sets minimum
ventilation rates, and WHO indoor guidelines cover CO, formaldehyde, and
radon. But ventilation trades off against **energy** - conditioning
outdoor air costs energy, so modern practice uses **demand-controlled
ventilation** (often driven by a CO2 sensor as a proxy for occupancy) and
**heat-recovery ventilators**.

Where ventilation is not enough, **filtration** cleans recirculated air -
**HEPA** filters for particles, activated carbon for gases. The COVID era
sharpened focus on **airborne transmission**, adding filtration and higher
ventilation as infection controls.

```mermaid
graph TD
    SRC["Indoor sources VOC CO radon mold"] --> ROOM["Room air concentration"]
    VENT["Ventilation outdoor air"] --> ROOM
    ROOM --> FILT["Filtration HEPA and carbon"]
    FILT --> ROOM
    ROOM --> EXP["Human exposure"]
    ENERGY["Energy cost of conditioning air"] --> VENT
```

Remember: indoor exposure dominates total exposure. Control it by cutting
sources, ventilating enough (balanced against energy), and filtering what
remains - the same source-transport-removal logic, applied to the room
you are sitting in.
