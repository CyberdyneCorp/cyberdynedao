# Terrain and imagery in 3D

A globe without relief is a smooth ball. Two distinct layers give it a real
surface:

- **Terrain** - the *shape* of the ground: elevation values (a **digital
  elevation model**, DEM) that push the globe's surface up into mountains
  and down into valleys. Cesium World Terrain and open sources like **SRTM**
  or **Copernicus DEM** provide global elevation.
- **Imagery** - the *appearance* draped over that shape: satellite or aerial
  pictures, or styled basemaps, served as tiles (often **OGC WMTS** or an
  XYZ tile scheme) and painted onto the terrain surface.

The two are decoupled on purpose: you can drape any imagery over any terrain.
Under the hood the globe is a **quantized-mesh** terrain surface, tiled and
served per view; imagery tiles are looked up by the same tile pyramid and
textured on.

```javascript
// Add streamed world terrain plus an imagery layer over it
const viewer = new Cesium.Viewer("cesiumContainer", {
  terrain: Cesium.Terrain.fromWorldTerrain(),        // the elevation shape
});
// Drape a WMTS/tiled imagery source on top of the terrain
const imagery = await Cesium.IonImageryProvider.fromAssetId(3954);
viewer.imageryLayers.addImageryProvider(imagery);    // the appearance
// Vertical exaggeration makes subtle relief readable
viewer.scene.verticalExaggeration = 1.5;
```

Because both layers are **tiled pyramids**, the globe requests only the tiles
that cover the current view, at the zoom level that matches the camera
distance - close in, high-detail tiles; far away, coarse ones. This is the
same **level-of-detail** idea that runs through all 3D geospatial streaming.

Practical points that trip people up:

- **Heights need a datum** - a terrain height is above a reference (an
  ellipsoid or a geoid/mean-sea-level model). Mixing datums misplaces things
  vertically.
- **Imagery and terrain resolution differ** - crisp imagery over coarse
  terrain still looks flat; you need both to be detailed for realism.
- **Draping vs clamping** - vector features and models can be **clamped to
  terrain** so they sit on the ground rather than floating or sinking.

```mermaid
graph TD
    DEM["Elevation model DEM"] --> TMESH["Quantized mesh terrain"]
    TMESH --> SURFACE["Globe surface shape"]
    IMGSRC["Imagery tiles WMTS or XYZ"] --> DRAPE["Drape over surface"]
    SURFACE --> DRAPE
    DRAPE --> VIEW["Detailed 3D ground by view"]
    CAM["Camera distance"] --> LOD["Pick tile level of detail"]
    LOD --> VIEW
```

Remember: terrain is the shape, imagery is the skin, and both stream as tile
pyramids chosen by the camera - detail where you look, coarse everywhere else.
