# Coordinate systems and geographic coordinates

To locate anything on Earth we need agreed numbers. **Geographic
coordinates** use two angles measured from the centre of the Earth:

- **Latitude** (often written the Greek letter phi) - the angle north or
  south of the **equator**, from 0 degrees at the equator to plus 90 at
  the North Pole and minus 90 at the South Pole. Lines of equal latitude
  are **parallels**.
- **Longitude** (often written lambda) - the angle east or west of the
  **prime meridian** (through Greenwich), from 0 to plus or minus 180
  degrees. Lines of equal longitude are **meridians**.

These angles only mean something once we fix the **shape** we are
measuring against. The Earth is not a perfect sphere; it bulges at the
equator, so we model it as an **ellipsoid** (a flattened sphere). A
**datum** ties that ellipsoid to the real Earth - it defines where the
model sits. The modern global datum is **WGS84**, what GPS reports, with
EPSG code **4326**.

A coordinate is meaningless without its datum. The same numbers on NAD27
versus WGS84 can differ by hundreds of metres on the ground.

Coordinates are written **latitude, longitude** in most geographic
contexts, but many tools (and GeoJSON) use **longitude, latitude** - the
math order x, y. Always check.

```text
The Eiffel Tower in WGS84 (EPSG:4326):
    latitude  =  48.8584 degrees N   (phi)
    longitude =   2.2945 degrees E   (lambda)

Degrees-minutes-seconds <-> decimal degrees:
    48 deg 51 min 30.2 sec N
    = 48 + 51/60 + 30.2/3600
    = 48.8584 degrees

GeoJSON writes it x,y (lon,lat):  [2.2945, 48.8584]
```

```mermaid
graph TD
    EARTH["Real Earth surface"] --> ELL["Ellipsoid model WGS84"]
    ELL --> DATUM["Datum ties model to Earth"]
    DATUM --> LAT["Latitude phi north south"]
    DATUM --> LON["Longitude lambda east west"]
    LAT --> COORD["A located point"]
    LON --> COORD
```

Remember: latitude and longitude are angles on an ellipsoid fixed by a
datum. State the datum (usually WGS84) or the numbers are ambiguous.
