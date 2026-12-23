# OGC web services (WMS, WFS, WMTS)

Not all map data is your own GeoJSON or a tidy XYZ tileset. Governments,
agencies and GIS platforms publish data through **OGC** (Open Geospatial
Consortium) standards - vendor-neutral protocols so any client can consume
any compliant server. Three are essential for the web:

- **WMS - Web Map Service.** The server renders the map and returns a
  **picture** for a requested bounding box, size and layers. You get an
  image you cannot restyle, but it is universal and simple. Every WMS
  supports **GetCapabilities** (what layers exist) and **GetMap** (draw
  this area).
- **WFS - Web Feature Service.** Returns the actual **vector features**
  (as GML or GeoJSON), which you can style, query and edit client-side -
  the data itself, not a picture.
- **WMTS - Web Map Tile Service.** Serves **pre-rendered tiles** on a
  fixed grid, like XYZ but with a formal OGC capabilities description. It
  is cacheable and fast, unlike the dynamic per-request WMS GetMap.

The quick way to choose: **WMS** = a rendered image on demand; **WFS** =
the raw features to work with; **WMTS** = cached tiles for speed.

A WMS GetMap request is just a URL with query parameters:

```text
https://ows.example.com/wms?
  SERVICE=WMS&
  VERSION=1.3.0&
  REQUEST=GetMap&
  LAYERS=topo:contours&
  CRS=EPSG:3857&
  BBOX=-14000,6700000,-13000,6710000&
  WIDTH=512&HEIGHT=512&
  FORMAT=image/png
```

The server draws the requested `LAYERS` inside `BBOX` in the given `CRS`
and returns a PNG. A WMTS request instead names a tile by
`TileMatrix/TileRow/TileCol` - the OGC equivalent of z/x/y.

```mermaid
graph TD
    CLIENT["Web map client"] --> WMS["WMS GetMap"]
    CLIENT --> WFS["WFS GetFeature"]
    CLIENT --> WMTS["WMTS GetTile"]
    WMS --> IMG["Rendered image"]
    WFS --> FEAT["Vector features GML or GeoJSON"]
    WMTS --> TILE["Pre rendered tile on a grid"]
```

Remember: the OGC standards make maps interoperable - **WMS** returns a
rendered image, **WFS** returns editable features, **WMTS** returns cached
tiles - and all describe themselves via **GetCapabilities**.
