# Vector tiles and MapLibre GL

Traditional **raster tiles** are pre-rendered pictures: the cartography is
baked in, so you cannot restyle them in the browser, and text does not
rotate cleanly. **Vector tiles** send the raw **geometry and attributes**
instead of a picture - roads as lines, buildings as polygons, places as
points - encoded compactly in the **Mapbox Vector Tile (MVT)** format
(protocol-buffer binary). The browser then draws them with the GPU using
**WebGL**.

Because the client has the actual data, vector tiles bring big
advantages:

- **Style at runtime** - change colours, widths, and which layers show
  without regenerating any tiles.
- **Smooth zoom and rotation** - geometry is drawn at any scale and angle;
  labels stay upright and crisp.
- **Smaller and sharper** - one vector tileset serves every zoom and
  looks crisp on high-density (retina) screens.
- **Interactivity** - features carry attributes, so hover and click can
  read real properties.

**MapLibre GL JS** is the leading open-source library for vector tiles
(a community fork of Mapbox GL JS). You give it a **style document** -
JSON that names the tile **sources** and the **layers** that paint them:

```json
{
  "version": 8,
  "sources": {
    "osm": {
      "type": "vector",
      "tiles": ["https://tiles.example.com/{z}/{x}/{y}.pbf"],
      "maxzoom": 14
    }
  },
  "layers": [
    { "id": "bg", "type": "background",
      "paint": { "background-color": "#f0f0e8" } },
    { "id": "roads", "type": "line", "source": "osm",
      "source-layer": "transportation",
      "paint": { "line-color": "#c88", "line-width": 1.5 } }
  ]
}
```

The tile URL still uses **{z}/{x}/{y}**, but ends in **.pbf** (or .mvt)
because the payload is vector data, not an image.

```mermaid
graph LR
    SRC["Vector tile source pbf"] --> DEC["Decode MVT geometry"]
    DEC --> STYLE["Apply style document"]
    STYLE --> GPU["Render with WebGL"]
    GPU --> INT["Interact hover and click"]
    STYLE --> RESTYLE["Restyle live no re render"]
```

Remember: vector tiles ship geometry plus attributes, not pixels, so the
client can restyle live, zoom and rotate smoothly, and read feature
properties - MapLibre GL renders them on the GPU from a JSON style.
