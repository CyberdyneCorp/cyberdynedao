# Coordinates, maps and the shape of the Earth

To say *where* something is, you need a **coordinate reference system
(CRS)** - and that starts with the shape of the Earth. The Earth is not a
sphere; it bulges at the equator. We model it in layers:

- **Ellipsoid** - a smooth mathematical approximation of the Earth's shape
  (for example the **WGS84** ellipsoid used by GPS).
- **Geoid** - the true, lumpy surface of equal gravity (mean sea level).
  Elevations are usually measured against the geoid.
- **Datum** - ties the ellipsoid to real points on the ground, so
  coordinates line up with reality. WGS84 is the global datum GPS uses.

**Geographic coordinates** are latitude and longitude in degrees on the
ellipsoid. The most common system is **WGS84 / EPSG:4326**:

```text
San Francisco City Hall
  latitude  =  37.7793 deg N
  longitude = -122.4193 deg W
  CRS       = WGS84 (EPSG:4326)
```

Every CRS has an **EPSG code** - a short number that names it exactly.
EPSG:4326 is lat/lon on WGS84.

A globe is round but screens and paper are flat, so we use a **map
projection** to flatten the Earth - and every projection distorts
something (area, shape, distance, or direction). You cannot preserve all
of them at once:

- **Web Mercator (EPSG:3857)** - used by nearly every web map; preserves
  shape and direction but badly inflates area near the poles (Greenland
  looks huge).
- **UTM (Universal Transverse Mercator)** - splits the world into 60 zones,
  each with meter-based coordinates and low distortion. Great for
  measurement and engineering.

```mermaid
graph TD
    EARTH["Real Earth lumpy"] --> GEOID["Geoid mean sea level"]
    EARTH --> ELL["Ellipsoid WGS84"]
    ELL --> DATUM["Datum ties to the ground"]
    DATUM --> GEOG["Geographic lat lon EPSG 4326"]
    GEOG --> PROJ["Projection to a flat map"]
    PROJ --> WM["Web Mercator EPSG 3857"]
    PROJ --> UTM["UTM zones meters"]
```

The one rule to carry forward: **coordinates are meaningless without their
CRS**. Always know whether numbers are degrees or meters, and which datum
and projection they use, before you compare or combine them.
