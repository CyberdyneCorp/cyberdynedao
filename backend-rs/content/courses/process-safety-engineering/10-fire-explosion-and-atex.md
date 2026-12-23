# Fire, explosion and ATEX

Most catastrophic energy releases come from **fire and explosion**. The
starting point is the **fire triangle**: **fuel + oxidizer + ignition**.
Remove any side and combustion cannot occur - the basis of both prevention
(exclude ignition, inert with nitrogen) and firefighting.

A flammable gas or vapor only burns within its **flammable range**,
between the **Lower Flammable Limit (LFL)** and **Upper Flammable Limit
(UFL)** in air. Below the LFL the mixture is too lean, above the UFL too
rich. The most dangerous cloud sits between them.

Key fire and explosion phenomena:

- **Pool fire / jet fire** - burning liquid pool or pressurized leak; heat
  radiation can escalate to nearby equipment (a **domino** effect).
- **Flash fire** - a flammable cloud ignites and burns back to the source
  with little overpressure.
- **VCE (vapor cloud explosion)** - a large congested cloud ignites and
  the flame accelerates, producing damaging **overpressure** (Buncefield,
  Flixborough).
- **BLEVE** - a pressure vessel of liquid above its atmospheric boiling
  point fails in a fire; the flashing liquid produces a huge fireball.
- **Dust explosion** - combustible dust (flour, sugar, metals) suspended
  in air; needs the fire triangle **plus** confinement and dispersion (the
  **dust pentagon**).

Where a flammable atmosphere may occur, electrical and mechanical ignition
sources must be controlled. This is **hazardous area classification**,
governed in Europe by the **ATEX** directives and internationally by **IEC
60079**. Areas are divided into **zones** by how often a flammable
atmosphere is present, and only suitably certified equipment is allowed:

```text
Gas/vapor zones (IEC 60079 / ATEX)
-----------------------------------------------------------
Zone 0  Explosive atmosphere present continuously or long periods
Zone 1  Likely to occur in normal operation occasionally
Zone 2  Not likely in normal operation; only briefly if it does
(Dust equivalents: Zone 20 / 21 / 22)

Equipment must carry an Ex marking suited to the zone, e.g.
  Ex db IIB T3 Gb  -> flameproof enclosure, gas group IIB,
                      max surface temp class T3 (<= 200 C)
```

A quick worked check - is a leak concentration flammable?

```text
Methane in air:  LFL = 5 percent vol,  UFL = 15 percent vol
Measured concentration near a flange leak = 8 percent vol

5 < 8 < 15   ->  inside the flammable range: IGNITABLE.
Action: eliminate ignition sources, ventilate/disperse, isolate leak.
```

```mermaid
graph TD
    FUEL["Fuel - flammable vapor"] --> TRI["Fire triangle"]
    OXY["Oxidizer - air"] --> TRI
    IGN["Ignition source"] --> TRI
    TRI --> RANGE{"Concentration between LFL and UFL"}
    RANGE -->|"yes"| BURN["Fire or explosion possible"]
    RANGE -->|"no"| SAFE["Too lean or too rich to burn"]
    BURN --> ATEX["Control ignition by ATEX zoning"]
```

Remember: combustion needs fuel, oxidizer and ignition together, only
within the LFL-to-UFL range; ATEX and IEC 60079 zone classification keeps
certified-only ignition sources out of places where flammable atmospheres
can form.
