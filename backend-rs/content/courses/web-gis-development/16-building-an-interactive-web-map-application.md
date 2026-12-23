# Building an interactive web map application

Now assemble the whole stack into a real application. Every piece from
this course has a place: a projection and tiling scheme, a base tile
source, a mapping library, your own GeoJSON data, an OGC service, and
interaction that ties it to the user.

A typical interactive web map is built in layers:

1. **Base layer** - an XYZ raster or vector-tile basemap for context
   (streets, terrain, satellite).
2. **Data layers (overlays)** - your features: GeoJSON you fetch, a WFS
   feed, or a vector tileset. Style them by their attributes.
3. **Interaction** - popups on click, hover highlights, a layer switcher,
   search/geocoding, and filtering that reads feature `properties`.
4. **State and performance** - fetch data lazily, cluster or switch to
   vector tiles when there are many features, and keep the base tiles on a
   CDN.

A common pattern: draw a basemap, load live data over HTTP, and react to
clicks:

```javascript
// Base map + live GeoJSON overlay + click interaction (Leaflet)
const map = L.map('map').setView([51.505, -0.09], 12);
L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png',
  { attribution: 'OpenStreetMap' }).addTo(map);

fetch('/api/sensors.geojson')            // your data endpoint
  .then(r => r.json())
  .then(data => {
    L.geoJSON(data, {
      onEachFeature: (f, layer) =>
        layer.on('click', () =>
          showPanel(f.properties.name, f.properties.reading))
    }).addTo(map);
  });
```

The whole architecture, end to end:

```mermaid
graph LR
    USER["User pans and clicks"] --> LIB["Mapping library"]
    LIB --> BASE["Base tile source XYZ"]
    LIB --> OVER["Overlay GeoJSON or WFS"]
    OVER --> API["Your data API"]
    LIB --> UI["Popups search and filters"]
    UI --> USER
```

Choosing the pieces: **Leaflet** plus GeoJSON for a simple points map;
**OpenLayers** when you need OGC services and many projections;
**MapLibre GL** with vector tiles when you want live styling, rotation and
large datasets. Put the base tiles on a CDN, serve your data as GeoJSON or
vector tiles, and let the library do the tile math.

Remember: an interactive web map is a base layer plus data overlays plus
interaction. Pick the library for your needs, feed it standard tiles and
GeoJSON, and the same tiling and projection foundations carry through.
