# The XYZ tiling scheme and Web Mercator

For tiles to line up into a seamless grid, the world must first be
flattened into a **square** that subdivides cleanly. That projection is
**Web Mercator**, code **EPSG:3857** (also seen as 900913). It maps the
Earth onto a square from roughly -85.06 to +85.06 degrees latitude (the
poles would stretch to infinity, so they are cut off). Coordinates are
stored in metres on this square, while your data is usually in longitude
and latitude, **EPSG:4326** (WGS84). The library converts between them.

On top of Web Mercator sits the **XYZ tiling scheme**. At **zoom 0** the
whole world is one tile. Each zoom level **doubles** the grid in each
direction: zoom z has a 2^z by 2^z grid, so 4^z tiles total. A tile is
addressed by three integers:

- **z** - the zoom level (0 = whole world, higher = more detail).
- **x** - the column, counting from 0 at the west (left) edge.
- **y** - the row, counting from 0 at the **north** (top) edge in the
  common XYZ/Google scheme. (The TMS scheme flips y to count from the
  south - a frequent source of upside-down tiles.)

The canonical URL template is:

```text
https://tile.example.com/{z}/{x}/{y}.png

zoom 0:  1 tile      (2^0 x 2^0)
zoom 1:  4 tiles     (2^1 x 2^1)
zoom 2: 16 tiles     (2^2 x 2^2)
zoom z: 2^z x 2^z    (4^z tiles total)

To convert lon/lat (degrees) to tile x/y at zoom z:
  n = 2^z
  x = floor( (lon + 180) / 360 * n )
  y = floor( (1 - ln(tan(lat_rad) + sec(lat_rad)) / pi) / 2 * n )
```

```mermaid
graph TD
    LONLAT["Lon lat in EPSG 4326"] --> PROJ["Project to Web Mercator 3857"]
    PROJ --> ZOOM["Pick zoom level z"]
    ZOOM --> GRID["Grid is 2 to the z squared"]
    GRID --> ADDR["Address tile by z x y"]
    ADDR --> URL["Fill z x y into tile URL"]
```

Remember: Web Mercator (EPSG:3857) makes the world a square, and the XYZ
scheme addresses every tile by z/x/y where each zoom doubles the grid -
watch the y-origin (top for XYZ, bottom for TMS).
