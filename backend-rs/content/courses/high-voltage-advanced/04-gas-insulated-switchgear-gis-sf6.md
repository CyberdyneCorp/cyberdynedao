# Gas-insulated switchgear (GIS) & SF6

A **gas-insulated switchgear (GIS)** packs busbars, breakers, disconnectors and
instrument transformers into earthed metal enclosures filled with pressurised
**sulphur hexafluoride (SF$_6$)**. Because SF$_6$ holds roughly three times the
field of air *and* its strength rises with pressure (the right branch of the
Paschen curve), a GIS substation is a fraction of the size of an air-insulated
one — decisive indoors, in cities and offshore.

SF$_6$ is also an outstanding **arc-quenching** medium, recombining fast after a
breaker interrupts current. Its drawbacks are serious: it is an extremely potent
**greenhouse gas** (very high GWP), so leakage is tightly regulated, and its
**arc by-products** are toxic, demanding careful handling — driving active
research into alternative gases.

A single-line view of a GIS bay shows the apparatus strung along the gas-filled
enclosure:

```mermaid
flowchart LR
  CABLE["incoming cable / line"] --> DS1["disconnector"]
  DS1 --> CB["SF6 circuit breaker"]
  CB --> ES["earthing switch"]
  ES --> BUS["GIS busbar (SF6 enclosure)"]
  BUS --> CT["current/voltage transformer"]
  CT --> OUT["outgoing feeder"]
```

GIS reliability hinges on cleanliness — a stray metallic particle in the gas
concentrates the field and triggers PD or flashover — so factory and on-site PD
testing (previous lesson) is essential before energising.

**Next:** insulation under DC stress.
