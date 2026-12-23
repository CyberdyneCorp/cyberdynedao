# Slippy map libraries (Leaflet, OpenLayers)

The interactive, draggable map is nicknamed a **slippy map**. You do not
build the tile math by hand - a JavaScript **mapping library** does it:
it tracks the view (center, zoom), computes the needed tile addresses,
fetches and positions tiles, handles panning and zooming, and draws your
overlays. Two long-established open-source libraries dominate:

- **Leaflet** - small (about 40 KB), simple, and beginner-friendly. Its
  API is a thin, readable wrapper over tile layers, markers and popups.
  Ideal for straightforward raster-tile maps with some data on top.
- **OpenLayers** - larger and more powerful. It handles many projections
  (not just Web Mercator), WMS/WMTS/WFS out of the box, vector layers,
  and advanced rendering. The choice when you need heavy GIS features.

A complete Leaflet map is famously short - a **tile layer** plus a marker:

```javascript
// Leaflet: a slippy map centred on London
const map = L.map('map').setView([51.505, -0.09], 13);

// raster basemap from an XYZ tile source (OpenStreetMap)
L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
  maxZoom: 19,
  attribution: 'Map data OpenStreetMap contributors'
}).addTo(map);

// a marker with a popup
L.marker([51.505, -0.09]).addTo(map)
  .bindPopup('Central London')
  .openPopup();
```

Notice the tile URL uses the same **{z}/{x}/{y}** template from the last
lesson - the library substitutes the numbers for each visible tile. The
core concepts are shared across libraries: a **Map** object, one or more
**layers** (base tiles plus overlays), a **view** (center and zoom), and
**controls** (zoom buttons, attribution, scale).

```mermaid
graph TD
    MAP["Map object"] --> VIEW["View center and zoom"]
    MAP --> BASE["Base tile layer"]
    MAP --> OVER["Overlay layers"]
    MAP --> CTRL["Controls zoom and attribution"]
    BASE --> TILES["XYZ tile source"]
    OVER --> DATA["Markers and geometries"]
```

Remember: a slippy map library turns view state into tile requests and
handles interaction for you. Reach for **Leaflet** for simple, light
maps; **OpenLayers** when you need many projections and native OGC
support.
