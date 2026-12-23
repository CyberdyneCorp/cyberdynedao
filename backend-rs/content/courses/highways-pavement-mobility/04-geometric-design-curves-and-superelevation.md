# Geometric design - curves and superelevation

**Geometric design** shapes the road so a vehicle at the **design speed**
can travel it safely and comfortably. It has two profiles that combine
into a 3D alignment: the **horizontal** (the plan view - straights and
curves) and the **vertical** (the elevation - grades and crest/sag
curves).

## Horizontal curves and superelevation

On a curve, a vehicle needs sideways force to turn. That comes from two
sources: **side friction** (f) between tyre and road, and
**superelevation** (e) - banking the road toward the inside of the curve.
The minimum radius that a design speed can safely hold is:

```text
Minimum radius (metric, V in km/h):

        V^2
R_min = ---------------
        127 x (e + f)

Example:  V = 100 km/h,  e_max = 0.08,  f = 0.12

        100^2            10,000
R_min = ------------- = --------- = 393 m
        127 x (0.20)      25.4

-> a 100 km/h curve needs a radius of at least ~393 m.
```

Larger radius = flatter, safer, more comfortable curve. Between the
straight and the circular curve a **transition (spiral) curve** eases the
steering and introduces the superelevation gradually.

## Vertical curves

Where two grades meet, a **parabolic vertical curve** smooths the change.
Its length is governed by **sight distance**: on a **crest** curve the
driver must see far enough to stop for an object ahead; on a **sag** curve
the concern is comfort and headlight throw at night. Length is expressed
through the **K value** (length per 1% change of grade):

```text
Curve length L = K x A

  where A = algebraic difference of grades (in %)
        K = design constant from the design speed and sight distance

Example:  grades +3% then -2%  ->  A = |3 - (-2)| = 5%
          design speed gives K = 52 (crest, stopping sight distance)

          L = 52 x 5 = 260 m of vertical curve
```

```mermaid
graph TD
    SPEED["Design speed"] --> HORIZ["Horizontal alignment"]
    SPEED --> VERT["Vertical alignment"]
    HORIZ --> RAD["Minimum radius from e and f"]
    HORIZ --> SPIRAL["Transition spiral"]
    VERT --> SIGHT["Sight distance controls length"]
    SIGHT --> KVAL["K value gives curve length"]
    RAD --> SAFE["Safe comfortable 3D alignment"]
    KVAL --> SAFE
```

Remember: the design speed sets the numbers, superelevation plus friction
hold a vehicle on the horizontal curve, and sight distance sizes the
vertical curve.
