# Deep foundations (piles, caissons)

When competent soil is too deep for footings, a **deep foundation**
transfers load past the weak upper layers to strong strata below. Piles
and caissons carry load two ways: **end (tip) bearing** on the firm layer
they reach, and **skin (shaft) friction** along their sides.

```text
Pile axial capacity - static formula:

    Q_ult = Q_tip + Q_shaft
    Q_tip   = q_p * A_tip           (unit tip resistance x tip area)
    Q_shaft = sum( f_s,i * A_side,i ) (unit skin friction x side area)

    Q_all = Q_ult / FS              (FS ~ 2.0 to 3.0)

Worked example - bored pile, D = 0.5 m, L = 12 m:
    A_tip  = pi/4 * 0.5^2 = 0.196 m^2
    A_side = pi * 0.5 * 12 = 18.85 m^2
    q_p    = 3000 kPa,  f_s = 40 kPa (average)

    Q_tip   = 3000 * 0.196   = 589 kN
    Q_shaft = 40 * 18.85     = 754 kN
    Q_ult   = 589 + 754      = 1343 kN
    Q_all   = 1343 / 2.5     = 537 kN
```

The main families:

- **Driven piles** - precast concrete, steel, or timber hammered into
  place. They displace soil (densifying sand) and their driving resistance
  is itself a capacity check.
- **Bored piles / drilled shafts** - a hole is augered and filled with
  reinforced concrete. Low vibration; can reach large diameters and depths.
- **Continuous flight auger (CFA)** - concrete pumped through a hollow
  auger as it withdraws; fast and quiet.
- **Caissons** - large-diameter shafts (sometimes hand or machine dug)
  that carry very heavy loads, common under bridge piers.

Piles rarely act alone: a group shares a **pile cap**, and **group
efficiency** (piles interfering with each other's stress bulbs) means the
group capacity is usually less than the sum of individual piles.

```mermaid
graph TD
    LOAD["Heavy load and weak upper soil"] --> DEEP["Deep foundation"]
    DEEP --> DRIVEN["Driven pile"]
    DEEP --> BORED["Bored pile or drilled shaft"]
    DEEP --> CAIS["Caisson"]
    DRIVEN --> CAP["Load into pile"]
    BORED --> CAP
    CAIS --> CAP
    CAP --> TIP["End bearing on firm stratum"]
    CAP --> SKIN["Skin friction along shaft"]
```

Remember: a deep foundation reaches down to strength the surface lacks,
splitting its capacity between the tip and the shaft - and a group of
piles is not simply the sum of its parts.
