# The Cesium digital globe

**CesiumJS** is the open-source JavaScript engine that most 3D geospatial
work in the browser is built on. It renders a **WGS84 digital globe** with
WebGL, streams terrain and imagery, and understands geospatial formats
(**glTF**, **3D Tiles**, GeoJSON, KML, CZML) natively. Cesium authored the
**3D Tiles** and (with the Khronos Group) uses **glTF** - the two OGC and
industry standards this course centres on.

The central object is the **Viewer**: it owns the globe, a **Scene**
(everything drawn), a **Camera**, and **entities** (your data). Creating a
globe and placing a point is only a few lines:

```javascript
// A full digital globe in the browser with CesiumJS
Cesium.Ion.defaultAccessToken = "YOUR_TOKEN";
const viewer = new Cesium.Viewer("cesiumContainer", {
  terrain: Cesium.Terrain.fromWorldTerrain(),   // streamed global terrain
});

// Longitude, latitude, height (metres) -> a point on the globe
viewer.entities.add({
  name: "Sydney Opera House",
  position: Cesium.Cartesian3.fromDegrees(151.2153, -33.8568, 10),
  point: { pixelSize: 12, color: Cesium.Color.CYAN },
});

viewer.zoomTo(viewer.entities);   // fly the camera to the data
```

A few ideas make Cesium a *geospatial* engine rather than a generic 3D one:

- **The globe is the coordinate system** - you author in real longitude,
  latitude, and height; Cesium converts to the internal 3D frame for you.
- **Streaming by default** - terrain, imagery, and 3D Tiles load
  progressively at the resolution the current view needs.
- **Ion and asset services** - **Cesium ion** hosts and tiles global terrain,
  imagery, and your uploaded datasets, but Cesium also reads open sources
  (OGC WMS/WMTS imagery, self-hosted 3D Tiles, glTF).
- **Entities vs primitives** - high-level **entities** (a point, a model, a
  path over time) are convenient; low-level **primitives** give raw control
  for performance.

```mermaid
graph TD
    VIEWER["Cesium Viewer"] --> SCENE["Scene"]
    VIEWER --> CAM["Camera"]
    SCENE --> GLOBE["WGS84 globe"]
    GLOBE --> TERR["Streamed terrain"]
    GLOBE --> IMG["Streamed imagery"]
    SCENE --> TILES["3D Tiles datasets"]
    SCENE --> MODELS["glTF models"]
    VIEWER --> ENT["Entities your data"]
```

Remember: Cesium gives you a real, streaming digital Earth addressed in
geographic coordinates - the platform on which terrain, glTF models, and 3D
Tiles all come together.
