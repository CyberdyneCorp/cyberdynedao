# Reference frames and plate motion (ITRF)

A datum is a concept; a **reference frame** is its concrete realisation - a
set of physical stations with published coordinates and velocities that let
you actually measure positions. The global gold standard is the
**International Terrestrial Reference Frame (ITRF)**, maintained by the IERS
and rebuilt every few years (ITRF2008, ITRF2014, ITRF2020) from four space
techniques: **GNSS, VLBI, SLR and DORIS**.

The crucial fact: the Earth's crust is **not rigid**. Tectonic plates move
a few centimetres per year, so a station's coordinates are only meaningful
**at a specific epoch**. ITRF therefore publishes, for each station, both a
position and a **velocity**:

```text
Position of an ITRF station at epoch t:

  X(t) = X(t0) + Vx * (t - t0)
  Y(t) = Y(t0) + Vy * (t - t0)
  Z(t) = Z(t0) + Vz * (t - t0)

Example: a station on the South American plate moving ~1.2 cm/yr.
  Over 10 years it shifts about 12 cm - larger than survey tolerance.

This is why a coordinate must always carry its epoch, e.g.
  "SIRGAS2000, epoch 2000.4"  or  "ITRF2014, epoch 2020.0".
```

To keep everyday coordinates stable, continental frames are **fixed to a
plate**: ETRS89 rotates with the stable part of Eurasia, NAD83 with North
America, and SIRGAS realisations are tied to ITRF at a reference epoch.
Within the plate the numbers barely change; the whole frame drifts relative
to global ITRF, which is exactly the point.

```mermaid
graph TD
    TECH["GNSS VLBI SLR DORIS"] --> ITRF["ITRF global frame"]
    ITRF --> POSVEL["Station position plus velocity"]
    PLATE["Plate motion cm per year"] --> POSVEL
    POSVEL --> EPOCH["Coordinate valid at an epoch"]
    ITRF --> PLATEFIX["Plate fixed frames ETRS89 NAD83 SIRGAS"]
    PLATEFIX --> STABLE["Local coordinates stay stable"]
```

Remember: ITRF gives positions and velocities so coordinates make sense
through time; always tag a coordinate with its **epoch** and frame, because
the ground itself is moving.
