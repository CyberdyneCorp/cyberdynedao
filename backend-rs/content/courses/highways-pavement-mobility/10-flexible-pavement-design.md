# Flexible pavement design

A **flexible pavement** (asphalt over granular layers) carries load by
**spreading** it through the layers - it flexes slightly under each wheel
and relies on the strength of every layer, especially the subgrade. Design
means choosing layer thicknesses so the structure survives the traffic
loads over its design life.

## Traffic in load repetitions, not vehicles

Pavements do not care about vehicles equally - a loaded truck axle does
thousands of times the damage of a car. So traffic is converted to
**ESALs** (Equivalent Single Axle Loads) using the AASHTO **fourth-power
law**: the damage of an axle rises with roughly the *fourth power* of its
load relative to the standard 80 kN (18 kip) single axle.

```text
Load equivalency factor (approx):

        ( axle load  )^4
LEF  = ( ----------- )
        ( 80 kN std  )

Example:  one 100 kN axle vs the 80 kN standard

        (100/80)^4 = (1.25)^4 = 2.44

-> a single 100 kN axle = 2.44 standard ESALs.
   A 160 kN axle = (2.0)^4 = 16 ESALs - one heavy axle
   does the damage of sixteen standard ones.
```

Sum the ESALs from every axle over the design life to get the design
traffic **W18**.

## The AASHTO structural number

The AASHTO flexible method rolls the whole layered structure into one
**Structural Number (SN)**, a weighted sum of thickness x strength:

```text
SN = a1*D1 + a2*D2*m2 + a3*D3*m3

  ai = layer coefficient (material strength)
  Di = layer thickness
  mi = drainage coefficient

Example: surface a1 = 0.44, D1 = 100 mm (4 in)
         base    a2 = 0.14, D2 = 200 mm (8 in), m2 = 1.0
         subbase a3 = 0.11, D3 = 150 mm (6 in), m3 = 1.0
   (in inches)
   SN = 0.44*4 + 0.14*8*1.0 + 0.11*6*1.0
      = 1.76 + 1.12 + 0.66 = 3.54
```

The required SN comes from the design equation using W18, the subgrade
stiffness (**resilient modulus** MR, or CBR in simpler methods),
reliability and the allowable loss of serviceability. You then pick real
layer thicknesses whose SN meets or exceeds the requirement.

```mermaid
graph LR
    TRAFFIC["Mixed traffic"] --> ESAL["Convert to ESALs"]
    ESAL --> W18["Design traffic W18"]
    SUBG["Subgrade MR or CBR"] --> REQ["Required structural number"]
    W18 --> REQ
    REQ --> LAYERS["Choose layer thicknesses"]
    LAYERS --> SNCHECK["Provided SN meets required SN"]
```

Remember: convert traffic to ESALs with the fourth-power law, translate
subgrade strength and traffic into a required SN, then thicken the layers
until the provided SN clears it.
