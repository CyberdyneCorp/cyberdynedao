# Orbit types for Earth observation (LEO, SSO, GEO)

Different missions need different orbits, and the choice is a trade
between **resolution**, **coverage**, and **revisit time**. Three regimes
dominate Earth observation.

- **Low Earth Orbit (LEO)** - roughly 500 to 900 km. Close to the ground,
  so high spatial resolution, but a narrow instantaneous footprint and a
  fast-moving nadir. A single satellite sees any given place only every
  few days. Most imaging missions (Landsat, Sentinel-2) live here.
- **Sun-synchronous Orbit (SSO)** - a special near-polar LEO (covered in
  the next lesson) that crosses each latitude at the **same local solar
  time**, giving consistent illumination for comparing images over time.
- **Geostationary Orbit (GEO)** - a circular equatorial orbit at
  **35786 km** with a period of exactly one sidereal day, so the satellite
  appears **fixed** over one spot on the equator. It sees a whole
  hemisphere continuously - ideal for weather (GOES, Meteosat) - but at
  coarse resolution because it is so far away.

The GEO altitude comes straight from Kepler's third law - solve for the
radius whose period equals one sidereal day:

```text
Solve T = 2*pi*sqrt(a^3 / mu) = 86164 s (one sidereal day)

  a^3 = mu * (T / (2*pi))^2
  a   = (398600 * (86164 / 6.2832)^2) ^ (1/3)
  a   ~ 42164 km  (from Earth's centre)
  altitude = 42164 - 6378 ~ 35786 km
```

The core trade-off: get **closer** for resolution (LEO) and you sacrifice
continuous, wide coverage; go **far** for a hemispheric, always-on view
(GEO) and you sacrifice resolution.

```mermaid
graph TD
    NEED["Mission need"] --> Q1{"Resolution or continuous view"}
    Q1 -->|"high resolution"| LEO["LEO 500 to 900 km"]
    Q1 -->|"always on hemisphere"| GEO["GEO 35786 km"]
    LEO --> SSO["Sun synchronous variant"]
    LEO --> REV["Revisit every few days"]
    GEO --> WX["Weather and full disc"]
```

Remember: LEO trades coverage for resolution, GEO trades resolution for a
continuous hemispheric view, and SSO is the LEO variant that fixes the
lighting.
