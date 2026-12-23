# Web mapping architecture and tiles

A world map at street-level detail is billions of pixels - far too big to
send to a browser at once. The solution that made modern web maps
possible (Google Maps, 2005) is **tiling**: the map is pre-cut into small,
fixed-size square images, typically **256 by 256 pixels**, arranged in a
grid at each zoom level. The browser only ever downloads the handful of
tiles that cover the current view.

This is why panning a web map feels seamless: as you drag, the library
requests the newly exposed tiles and drops the ones that scroll off
screen. Each tile has a stable address, so it can be **cached** anywhere
between the server and the browser (CDN, proxy, disk) and reused across
users. Pre-rendered tiles move the heavy cartography work to build time,
not request time.

The pieces of a web mapping stack:

- **Tile source** - a server (or static file store) that returns a tile
  image for a given address.
- **Mapping library** - JavaScript in the browser that computes which
  tiles the current view needs, fetches them, and positions them.
- **Base layers and overlays** - a background basemap plus your own data
  drawn on top.

A tile request follows a simple path:

```text
Browser view: center + zoom
  -> library computes needed tile addresses
  -> GET https://tiles.example.com/12/1205/1539.png
  -> CDN/cache hit? return; else origin renders and caches
  -> library places each 256x256 tile in the grid
```

```mermaid
graph LR
    VIEW["Map view center and zoom"] --> CALC["Library computes tile list"]
    CALC --> REQ["Request each tile by address"]
    REQ --> CACHE["CDN or cache"]
    CACHE --> ORIGIN["Tile server renders"]
    CACHE --> GRID["Place tiles in grid"]
    ORIGIN --> GRID
```

Remember: web maps are fast because the map is pre-cut into small,
cacheable, individually addressable tiles - the browser fetches only what
the current view needs.
