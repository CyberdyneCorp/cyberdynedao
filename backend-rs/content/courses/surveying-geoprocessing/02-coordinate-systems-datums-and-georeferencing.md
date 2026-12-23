# Coordinate systems, datums and georeferencing

The Earth is not a sphere - it is closer to an **ellipsoid** (flattened
at the poles). To give any point a position we first agree on a
**reference model**:

- **Ellipsoid** - the smooth mathematical surface (e.g. GRS80) that
  approximates the Earth's shape.
- **Datum** - an ellipsoid *plus* its orientation and origin fixed to the
  Earth. In Brazil the official datum is **SIRGAS2000**; older maps used
  SAD69 or Corrego Alegre, so you must know which datum your data uses or
  points shift by tens of metres.
- **Geoid** - the equipotential surface (mean sea level extended under the
  continents). Heights are usually referenced to it, not the ellipsoid.

A position can be given as **geographic coordinates** (latitude,
longitude, and height) or projected onto a flat plane so we can use metres
and simple geometry. The standard projection for surveying is **UTM
(Universal Transverse Mercator)**, which divides the world into 6-degree
zones and gives each point an **Easting (E)** and **Northing (N)** in
metres.

**Georeferencing** means tying a survey, an image or a drawing to a known
coordinate system so it lines up with everything else.

A key height relationship - the ellipsoidal height h from GNSS is not the
orthometric height H the project needs:

```text
h = H + N

where:
  h = ellipsoidal height (measured by GNSS, relative to the ellipsoid)
  H = orthometric height (relative to the geoid / mean sea level)
  N = geoid undulation (from a model such as MAPGEO2015)

Example: GNSS gives h = 812.400 m, model gives N = -6.200 m
  H = h - N = 812.400 - (-6.200) = 818.600 m
```

```mermaid
graph TD
    EARTH["Real Earth surface"] --> ELL["Ellipsoid GRS80"]
    ELL --> DATUM["Datum SIRGAS2000"]
    DATUM --> GEO["Geographic lat lon height"]
    DATUM --> UTM["UTM projection Easting Northing"]
    GEO --> REF["Georeferenced data"]
    UTM --> REF
```

Remember: always know your **datum and projection**. Coordinates without
them are meaningless - and mixing datums is a classic, costly mistake.
