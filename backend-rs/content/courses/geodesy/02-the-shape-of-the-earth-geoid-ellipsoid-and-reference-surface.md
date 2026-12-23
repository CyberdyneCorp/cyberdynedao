# The shape of the Earth: geoid, ellipsoid and reference surfaces

The Earth is not a sphere and not a smooth solid. Geodesy uses three
nested ideas of its shape, each useful for a different job.

- **The topographic surface** - the real land and sea floor, mountains and
  valleys. Too irregular to compute on directly.
- **The geoid** - the equipotential surface of the Earth's gravity field
  that best matches **mean sea level** at rest, extended under the
  continents. It is bumpy because gravity varies with mass distribution.
  This is the surface that defines "up" and "down" and true heights.
- **The ellipsoid** - a smooth mathematical surface, an ellipse of
  rotation, chosen to approximate the geoid. Because it has a simple
  equation, we do all coordinate geometry on it.

An ellipsoid is defined by two numbers: the **semi-major axis** `a`
(equatorial radius) and the **flattening** `f`. The **GRS80** and
**WGS84** ellipsoids are almost identical:

```text
GRS80 / WGS84 defining parameters
  a = 6378137.0 m                  (semi-major axis, equator)
  1/f = 298.257222101  (GRS80)     (inverse flattening)
  1/f = 298.257223563  (WGS84)

  flattening        f  = (a - b) / a
  semi-minor axis   b  = a * (1 - f)  = 6356752.314 m
  first eccentricity  e^2 = 2f - f^2  = 0.0066943800

  polar-vs-equator difference: a - b  ~= 21385 m (about 21 km)
```

So the Earth is flattened at the poles by roughly 21 km - small relative
to a 6378 km radius (about 0.3%), which is why a sphere is a decent quick
approximation but never good enough for surveying.

```mermaid
graph TD
    TOPO["Topographic surface real terrain"] --> GEOID["Geoid equipotential mean sea level"]
    GEOID --> ELL["Ellipsoid smooth math surface"]
    ELL --> USE["Used for coordinate geometry"]
    GEOID --> HGT["Defines true heights and up"]
```

Remember: the **geoid** is physical reality that gravity defines; the
**ellipsoid** is the convenient model we compute on. The gap between them
is the geoid undulation, covered in a later lesson.
