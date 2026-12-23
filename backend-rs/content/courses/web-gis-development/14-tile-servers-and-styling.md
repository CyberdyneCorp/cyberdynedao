# Tile servers and styling

Where do the tiles come from? Something has to turn your source data
(OpenStreetMap extracts, PostGIS tables, GeoTIFF rasters) into the tiles
the browser requests. That is a **tile server**, and there are two broad
approaches:

- **Pre-rendered (cached) tiles** - generate every tile ahead of time and
  store them as files or in a **MBTiles**/**PMTiles** archive. Serving is
  then just static file delivery - extremely fast and cheap, ideal for a
  stable basemap. The cost is storage and a slow build.
- **On-the-fly (dynamic) tiles** - render each tile when first requested,
  then cache it. Best when data changes often, at the cost of CPU on the
  first hit.

Common open-source tile servers include **GeoServer** and **MapServer**
(full OGC WMS/WFS/WMTS), **TileServer GL** and **Martin** (vector tiles
from MBTiles or PostGIS), and **tippecanoe** for building vector tilesets.

**Styling** is where the tiles become a map you want to look at, and it
differs by tile type:

- **Raster tiles** are styled at **render time** on the server (e.g. a
  Mapnik or SLD stylesheet). To change the look you regenerate the tiles.
- **Vector tiles** are styled in the **browser** with a style document.
  The same tiles can power a light theme, a dark theme, or a data
  overlay - no re-rendering.

The **SLD (Styled Layer Descriptor)** is the OGC XML standard for
server-side styling; a rule sets the paint for a feature type:

```text
Rule: roads (motorway)
  Filter:  class = 'motorway'
  Stroke:  color #e892a2, width 3px
  Label:   name, font 10px, halo white 1.5px

Zoom control (scale denominators):
  show motorways   when 1:zoom >= 1:2,000,000
  show local roads when 1:zoom >= 1:50,000
```

```mermaid
graph LR
    DATA["Source data OSM PostGIS raster"] --> SERVER["Tile server"]
    SERVER --> PRE["Pre rendered cached tiles"]
    SERVER --> DYN["On the fly rendered tiles"]
    PRE --> RASTERSTYLE["Raster styled at render time"]
    DYN --> VECTORSTYLE["Vector styled in the browser"]
    VECTORSTYLE --> THEMES["Many themes one tileset"]
```

Remember: a tile server turns source data into tiles, pre-rendered for
speed or dynamic for freshness. Raster tiles bake the style in at render
time; vector tiles are styled live in the browser from one tileset.
