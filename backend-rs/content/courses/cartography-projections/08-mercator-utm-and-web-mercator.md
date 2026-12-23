# Mercator, UTM and Web Mercator

Three cylindrical projections dominate everyday geospatial work, and
knowing how they differ prevents real mistakes.

**Mercator (1569)** is **conformal** - it preserves angles, so a line of
constant compass bearing (a rhumb line) is straight. That made it perfect
for **sea navigation**. The cost: area distortion explodes toward the
poles. Greenland looks as big as Africa but is about 14 times smaller.
Never use plain Mercator to compare sizes.

**UTM (Universal Transverse Mercator)** solves the distortion problem by
**dividing the world into 60 zones**, each 6 degrees of longitude wide,
and applying a Transverse Mercator (cylinder turned on its side, tangent
along a central meridian) to each. Within a zone, distortion is tiny and
coordinates are in **metres** - ideal for surveying and engineering. The
catch: a UTM coordinate is only valid **within its zone**. Each zone has
its own EPSG code.

**Web Mercator (EPSG:3857)** is what Google Maps, OpenStreetMap and nearly
every web map use. It is Mercator computed on a **sphere** for speed,
which makes it *not quite* conformal and definitely not equal-area, but it
tiles cleanly into a square and renders fast. Great for a slippy web map,
wrong for area analysis.

```text
UTM zone from longitude:
    zone = floor((lon + 180) / 6) + 1

    lon = 2.29 E  ->  floor(182.29 / 6) + 1 = 31   (Paris = zone 31N)

EPSG codes for that zone:
    32631  = WGS84 / UTM zone 31N   (northern hemisphere)
    32731  = WGS84 / UTM zone 31S   (southern hemisphere)
```

```mermaid
graph TD
    MERC["Mercator conformal"] --> NAV["Straight rhumb lines for navigation"]
    MERC --> BADAREA["Area exaggerated toward poles"]
    UTM["UTM 60 zones of 6 degrees"] --> METRES["Metre coordinates low distortion"]
    UTM --> ZONE["Valid only inside one zone"]
    WEB["Web Mercator EPSG 3857"] --> TILES["Fast square web map tiles"]
    WEB --> NOAREA["Not for area analysis"]
```

Remember: Mercator preserves angles not area; UTM gives low-distortion
metres but only within its 6-degree zone; Web Mercator (3857) is the web
map default - convenient to draw, wrong for measuring area.
