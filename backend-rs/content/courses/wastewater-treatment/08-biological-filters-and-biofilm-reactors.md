# Biological filters and biofilm reactors

Instead of keeping biomass in suspension, **attached-growth** systems let
bacteria grow as a **biofilm** on a fixed or moving surface; the
wastewater flows past and the film does the work. Because the biomass
clings to media, it is not washed out, so these systems are robust to flow
swings and simple to operate.

The main types:

- **Trickling filter (filtro biologico percolador)** - wastewater is
  sprinkled over a bed of stone or plastic media; a biofilm grows on the
  media and air moves through the voids. Sized by **hydraulic** and
  **organic loading** rates.
- **RBC (rotating biological contactor)** - discs on a slow-turning shaft
  dip in and out of the wastewater, alternately absorbing substrate and
  oxygen.
- **MBBR (moving bed biofilm reactor)** - small plastic carriers float in
  an aerated tank, giving huge biofilm surface area in a compact volume.

The design driver is the **specific surface area** of the media: more
area means more biofilm means more treatment per cubic metre. That is why
plastic media (100 to 200 m2/m3, or far more for MBBR carriers) replaced
stone (about 40 to 70 m2/m3).

```text
Design example - trickling filter organic loading

Given:
  BOD load to filter = 700 kg BOD/day
  Filter media volume required at a loading of
    Lv = 0.5 kg BOD per m3 per day (low-rate stone filter)

Media volume:
  V = load / Lv = 700 / 0.5 = 1,400 m3

If depth H = 2.0 m, plan area:
  A = V / H = 1,400 / 2.0 = 700 m2
  Diameter D = sqrt(4A/pi) = sqrt(4 x 700 / 3.1416) = about 29.9 m
```

```mermaid
graph TD
    IN["Settled sewage sprinkled on top"] --> MEDIA["Media with biofilm"]
    AIR["Air flows through the voids"] --> MEDIA
    MEDIA --> BIO["Biofilm degrades organics"]
    BIO --> SLOUGH["Excess biofilm sloughs off"]
    SLOUGH --> CLAR["Secondary clarifier"]
    CLAR --> OUT["Treated effluent"]
```

Remember: biofilm reactors trade the aeration control of activated sludge
for the ruggedness of biomass that cannot wash away. Media surface area is
the parameter that governs their capacity.
