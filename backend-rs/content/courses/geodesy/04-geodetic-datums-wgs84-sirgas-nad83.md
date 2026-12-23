# Geodetic datums (WGS84, SIRGAS, NAD83)

An ellipsoid is just a shape. A **geodetic datum** pins that shape to the
Earth: it fixes the ellipsoid's **size, orientation and origin** relative
to the real planet, so that a latitude and longitude actually correspond
to a place. Same lat/lon on two different datums can be hundreds of metres
apart on the ground.

Two families of datum:

- **Geocentric (global) datums** put the ellipsoid centre at the Earth's
  centre of mass, so they work worldwide with GNSS. **WGS84** (used by GPS)
  and the ITRF-based continental frames are geocentric.
- **Local (classical) datums** fit an ellipsoid to one region only, so it
  hugged the geoid well there in the pre-satellite era but has an offset
  origin. Older national datums are like this.

Key modern datums you will meet:

```text
Datum       Ellipsoid   Region / role                  EPSG (geographic)
---------   ---------   ----------------------------   -----------------
WGS84       WGS84       Global, native to GPS          EPSG:4326
NAD83       GRS80       North America                  EPSG:4269
SIRGAS2000  GRS80       Latin America (ITRF-based)     EPSG:4674
ETRS89      GRS80       Europe (fixed to Eurasia)      EPSG:4258
```

**SIRGAS** (Sistema de Referencia Geocentrico para las Americas) is the
modern geocentric datum for Latin America, realised from ITRF and
maintained by a continuous GNSS network. **NAD83** serves North America;
**ETRS89** serves Europe. Because tectonic plates drift, a
plate-fixed datum such as NAD83 or ETRS89 slowly diverges from the
purely global WGS84/ITRF over decades - by design, so coordinates within
the plate stay stable.

```mermaid
graph TD
    ELL["Ellipsoid a shape"] --> DATUM["Datum origin orientation scale"]
    DATUM --> GEO["Geocentric WGS84 SIRGAS NAD83"]
    DATUM --> LOCAL["Local classical regional fit"]
    GEO --> GNSS["Works globally with GNSS"]
    LOCAL --> OFFSET["Has an origin offset"]
```

Remember: a datum is what makes a coordinate mean a real place. Always
record which datum a coordinate is on - EPSG:4326 (WGS84) versus
EPSG:4674 (SIRGAS2000) can differ by metres depending on epoch and region.
