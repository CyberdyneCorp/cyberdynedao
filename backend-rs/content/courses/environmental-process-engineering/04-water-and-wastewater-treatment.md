# Water and wastewater treatment

Wastewater treatment removes pollutants in stages, each targeting a
different class of contaminant. The classic municipal train has three:

- **Primary (physical)** - screening and **sedimentation** let heavy
  solids settle and grease float. Removes suspended solids, little else.
- **Secondary (biological)** - microorganisms eat the dissolved organic
  matter, measured as **BOD** (biochemical oxygen demand). The workhorse is
  **activated sludge**: an aerated tank of microbes followed by a clarifier
  that settles the biomass, most of which is recycled.
- **Tertiary (polishing)** - removes nutrients (**nitrogen**,
  **phosphorus**), remaining solids, and pathogens (via filtration and
  **disinfection** - chlorine, UV, or ozone).

The key idea in biological treatment is giving the microbes enough time.
The **hydraulic retention time (HRT)** is simply tank volume over flow:

```text
Hydraulic retention time:  HRT = V / Q

V = 5000 m3   (aeration tank volume)
Q = 20000 m3/day (influent flow)

HRT = 5000 / 20000 = 0.25 day = 6 hours

Removal efficiency for a pollutant:
eta = (C_in - C_out) / C_in

C_in = 250 mg/L BOD, C_out = 20 mg/L BOD
eta = (250 - 20) / 250 = 0.92  ->  92 percent BOD removal
```

Longer retention (or more biomass) generally means more removal, up to a
point; too little and organics pass through untreated.

```mermaid
graph LR
    RAW["Raw wastewater"] --> PRI["Primary settle solids"]
    PRI --> SEC["Secondary activated sludge"]
    SEC --> CLAR["Clarifier settle biomass"]
    CLAR --> TER["Tertiary nutrients and filter"]
    TER --> DIS["Disinfection"]
    DIS --> OUT["Clean effluent"]
    CLAR --> RAS["Return sludge to aeration"]
```

Remember: treat in stages - physical first, biological for the dissolved
organics, then polish. Retention time and biomass set how much BOD you
actually remove.
