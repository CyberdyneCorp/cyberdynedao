# Influence lines and moving loads

Dead load sits still, but a **truck on a bridge or a crane on a rail
moves**. The critical question becomes: *where must the moving load stand to
make a given response - a reaction, a shear, a moment at one section - as
large as possible?* The tool for this is the **influence line**.

An **influence line** is a graph of one specific response (say the moment at
midspan) as a **unit load moves** across the structure. Read it this way:
the ordinate under position x is the value of that response when the unit
load is at x. This is fundamentally different from a shear or moment diagram
(which fixes the load and varies the section); an influence line **fixes the
section and moves the load**.

For statically determinate structures the influence lines are made of
**straight segments**, a fact formalized by the **Muller-Breslau
principle**: the influence line for a reaction or internal force has the
same shape as the **deflected form** you get by releasing that restraint and
imposing a unit displacement. It turns drawing influence lines into a
kinematics sketch.

```mermaid
graph TD
    UNIT["Unit load moves across span"] --> IL["Influence line for one response"]
    IL --> MB["Muller Breslau, release the restraint"]
    MB --> SHAPE["Deflected shape gives the ordinates"]
    SHAPE --> PLACE["Place moving loads at the peaks"]
    PLACE --> POINT["Point load times peak ordinate"]
    PLACE --> UDL["Distributed load times area under line"]
    POINT --> DESIGN["Maximum design response"]
```

Using an influence line to find the maximum effect:

- A **concentrated load** P gives its largest effect when placed at the
  **peak ordinate**: response = P times (peak ordinate).
- A **uniform load** w gives response = w times (**area** under the
  influence line over the loaded length) - so load only the parts of the
  span where the ordinate has the sign you want.

```text
Example - midspan moment, simply supported span L.
The influence line for M at midspan is a triangle,
peak ordinate at midspan = L/4.

Single moving wheel P at midspan:
        M_max = P * (L/4)

Full moving uniform load w over the whole span:
        area of triangle = (1/2) * base * height
                         = (1/2) * L * (L/4) = L^2/8
        M_max = w * (L^2/8) = w*L^2/8   (matches the UDL result - good)
```

Bridge codes (AASHTO LRFD, ABNT NBR 7188 with its TB-450 vehicle, Eurocode
Load Model 1) specify exactly these moving load patterns; influence lines
are how you position them to envelope the worst case at each section.
