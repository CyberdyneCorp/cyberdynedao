# Geodetic, geocentric and cartesian coordinates

The same point can be written in several coordinate systems. Three matter
most in geodesy, and you must be able to convert between them.

- **Geodetic (ellipsoidal) coordinates** - latitude `phi`, longitude
  `lambda`, and ellipsoidal height `h`. This is the familiar lat/lon/height
  measured relative to the ellipsoid. Latitude here is *geodetic*: the
  angle of the ellipsoid normal, not a line to the centre.
- **Geocentric cartesian coordinates** - `X, Y, Z` in a right-handed frame
  with origin at the Earth's centre of mass, Z toward the pole, X toward
  the prime meridian at the equator. This is what GNSS actually solves in,
  often called **ECEF** (Earth-Centred, Earth-Fixed).
- **Geocentric latitude** - the angle from the equator of a straight line
  to the Earth's centre. It differs from geodetic latitude because the
  ellipsoid normal does not pass through the centre (except at the equator
  and poles).

The forward conversion **geodetic to ECEF** is exact and closed-form:

```text
Given phi, lambda, h on an ellipsoid (a, e^2):

  N(phi) = a / sqrt(1 - e^2 * sin^2(phi))     (prime vertical radius)

  X = (N + h) * cos(phi) * cos(lambda)
  Y = (N + h) * cos(phi) * sin(lambda)
  Z = (N * (1 - e^2) + h) * sin(phi)

Example: phi = -23.5 deg, lambda = -46.6 deg, h = 760 m (Sao Paulo area)
  N ~= 6385590 m
  X ~=  4020 km, Y ~= -4254 km, Z ~= -2530 km
```

The reverse (ECEF back to phi, lambda, h) needs iteration or a closed
approximation such as Bowring's method, because latitude and height are
coupled through `N(phi)`.

```mermaid
graph LR
    GEO["Geodetic phi lambda h"] --> ECEF["ECEF cartesian X Y Z"]
    ECEF --> GEO2["Back to geodetic by iteration"]
    GEO --> NOTE["Geodetic latitude is the normal angle"]
    ECEF --> GNSS["GNSS solves natively in ECEF"]
```

Remember: geodetic lat/lon/height is what humans read, ECEF X/Y/Z is what
GNSS computes, and geodetic latitude is not the same as geocentric
latitude - never confuse the two.
