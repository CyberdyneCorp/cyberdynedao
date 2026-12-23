# Iron, manganese and hardness removal

Some of the most common water problems are not pathogens or turbidity but
**dissolved minerals**, especially in groundwater. Three classics: **iron**,
**manganese**, and **hardness**. They are aesthetic and operational
nuisances more than acute health risks, but customers notice them fast.

**Iron (Fe) and manganese (Mn)** dissolve in oxygen-poor groundwater as
Fe(II) and Mn(II). They are colourless underground, but once exposed to air
they **oxidize** to insoluble Fe(III) and Mn(IV), staining laundry and
fixtures rust-brown or black and causing taste complaints. The standard
treatment is **oxidation followed by filtration**: aerate (or dose an
oxidant like chlorine, potassium permanganate or ozone) to precipitate the
metals, then filter out the particles. Manganese is slower to oxidize and
needs a higher pH than iron.

```text
Iron oxidation (simplified):
  4 Fe(2+) + O2 + 10 H2O -> 4 Fe(OH)3 (solid) + 8 H(+)

Oxidant demand (stoichiometry, approximate):
  O2 needed   ~ 0.14 mg per mg Fe(2+)
  Cl2 needed  ~ 0.62 mg per mg Fe(2+),  ~1.27 mg per mg Mn(2+)

Worked example:
  Raw Fe = 2.0 mg/L, Mn = 0.5 mg/L
  Chlorine demand = 2.0*0.62 + 0.5*1.27 = 1.24 + 0.64 = 1.88 mg/L
  (add this on top of the disinfection residual you want to keep)
```

**Hardness** is dissolved **calcium and magnesium** (Ca2+, Mg2+), reported
as mg/L of CaCO3. Hard water scales pipes and boilers and wastes soap; it
is not a health hazard. Two removal routes:

- **Lime softening** - add lime (and sometimes soda ash) to raise pH and
  precipitate CaCO3 and Mg(OH)2, which settle out. Good for large plants.
- **Ion exchange** - pass water through a resin that swaps Ca2+ and Mg2+
  for Na+; the resin is regenerated with brine. This is how household
  softeners work.

```text
Hardness classes (as CaCO3):
  Soft:            < 60 mg/L
  Moderately hard: 60 to 120 mg/L
  Hard:            120 to 180 mg/L
  Very hard:       > 180 mg/L
```

```mermaid
graph TD
    GW["Groundwater"] --> FEMN{"Fe and Mn present"}
    FEMN -->|"yes"| OX["Aerate or oxidize"]
    OX --> FILT["Filter out precipitates"]
    GW --> HARD{"Hardness high"}
    HARD -->|"lime"| LIME["Lime softening precipitate"]
    HARD -->|"resin"| IEX["Ion exchange swap for sodium"]
    FILT --> OUT["Treated water"]
    LIME --> OUT
    IEX --> OUT
```

Remember: iron and manganese are removed by oxidize-then-filter; hardness
is removed by lime softening or ion exchange. These are mostly aesthetic
and operational fixes, not disinfection.
