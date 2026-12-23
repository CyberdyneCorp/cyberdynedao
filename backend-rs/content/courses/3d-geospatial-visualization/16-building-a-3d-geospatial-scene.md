# Building a 3D geospatial scene

Now assemble every piece into one running scene. A realistic 3D geospatial
view layers, in order:

1. **The globe** - a WGS84 digital Earth (Cesium Viewer).
2. **Terrain** - streamed elevation gives the ground its shape.
3. **Imagery** - satellite or basemap tiles drape appearance over terrain.
4. **3D Tiles** - a city, photogrammetry mesh, or point cloud streams in by
   geometric error, its leaves being glTF.
5. **glTF models** - individual assets (a sensor, a vehicle) placed at ECEF
   positions with local ENU orientation.
6. **The camera** - flown to an ECEF position with heading/pitch/roll to
   frame the story; the GPU pipeline renders each frame.

One coherent CesiumJS scene does all of it:

```javascript
// A complete 3D geospatial scene: globe + terrain + tiles + model + camera
const viewer = new Cesium.Viewer("cesiumContainer", {
  terrain: Cesium.Terrain.fromWorldTerrain(),            // 2. terrain shape
});

// 4. Stream a massive 3D Tiles city dataset (leaves are glTF)
const city = await Cesium.Cesium3DTileset.fromIonAssetId(75343);
viewer.scene.primitives.add(city);

// 5. Place one glTF model at a real position, clamped upright via ENU
const pos = Cesium.Cartesian3.fromDegrees(-75.152, 39.947, 20);
viewer.entities.add({
  position: pos,
  orientation: Cesium.Transforms.headingPitchRollQuaternion(
    pos, new Cesium.HeadingPitchRoll(0, 0, 0)),          // local ENU upright
  model: { uri: "sensor.glb", minimumPixelSize: 64 },    // a .glb model
});

// 6. Fly the camera in to frame the scene
viewer.camera.flyTo({
  destination: Cesium.Cartesian3.fromDegrees(-75.152, 39.945, 900),
  orientation: { pitch: Cesium.Math.toRadians(-35) },
});
```

Everything you learned is present: geographic authoring converted to **ECEF**,
**terrain** and **imagery** as streamed tile pyramids, **3D Tiles** descending
by **geometric error**, **glTF** leaves and models loaded straight by the
**GPU pipeline**, and a **camera** positioned in the globe's 3D frame.

Good scenes also mind the details: enable lighting and the sun for realistic
**PBR** shading, clamp ground features to terrain, budget tiles for the
device, and keep level of detail honest so the pipeline stays fast.

```mermaid
graph TD
    GLOBE["WGS84 globe"] --> TERR["Streamed terrain"]
    TERR --> IMG["Draped imagery"]
    IMG --> TILES["3D Tiles by geometric error"]
    TILES --> MODELS["glTF models at ECEF"]
    MODELS --> CAM["Camera position and orientation"]
    CAM --> GPU["GPU pipeline renders frame"]
    GPU --> SCENE["Interactive 3D geospatial scene"]
```

Remember: a 3D geospatial scene is the whole course in one place - a
streaming globe of terrain, imagery, 3D Tiles, and glTF, addressed in ECEF
and drawn by the GPU. Start with the globe and add one layer at a time.
