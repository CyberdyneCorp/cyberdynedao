# 3D Tiles for massive datasets

A single glTF model is fine for one building. But a **whole city**, a
country-wide photogrammetry mesh, or a **billion-point LiDAR cloud** is far
too large to load at once. **3D Tiles** - an **OGC community standard**
created by Cesium - is how you *stream* such massive, heterogeneous 3D
geospatial datasets efficiently.

The core idea is a **spatial tree with level of detail**. The dataset is cut
into a **bounding-volume hierarchy**: a root tile covers the whole area at
coarse detail; its children cover smaller areas at finer detail, recursively.
The renderer walks the tree and loads a tile only if its bounding volume is
in view and its detail is warranted by the camera distance - the **geometric
error** (in metres) tells it when a tile is too coarse and it must descend to
children.

A `tileset.json` sketches this hierarchy; the leaf **content** is glTF (or
point-cloud) data:

```json
{
  "asset": { "version": "1.1" },
  "geometricError": 500,
  "root": {
    "boundingVolume": { "region": [-1.32, 0.70, -1.31, 0.71, 0, 240] },
    "geometricError": 250,
    "refine": "REPLACE",
    "content": { "uri": "city_root.glb" },
    "children": [
      { "boundingVolume": { "region": [-1.32, 0.70, -1.315, 0.705, 0, 180] },
        "geometricError": 60,
        "content": { "uri": "tiles/block_0.glb" } }
    ]
  }
}
```

Concepts worth pinning down:

- **Geometric error** - the screen-space error (roughly, how wrong a tile
  looks) if you stop here. When it exceeds a threshold, the engine loads the
  finer children. This is the streaming decision.
- **Refinement: REPLACE vs ADD** - a finer tile either *replaces* its parent
  (photogrammetry meshes) or *adds* to it (point clouds accumulate detail).
- **Heterogeneous content** - the same standard streams photogrammetry,
  BIM/CAD, 3D buildings, and massive point clouds, because leaves are just
  glTF or point data.
- **Metadata** - per-feature properties (e.g. each building's height, ID) ride
  along, so tiles are queryable and stylable, not just pretty geometry.

```mermaid
graph TD
    ROOT["Root tile coarse detail"] --> C1["Child tile finer"]
    ROOT --> C2["Child tile finer"]
    C1 --> G1["glTF or point content"]
    C2 --> G2["glTF or point content"]
    CAM["Camera view and distance"] --> GE["Check geometric error"]
    GE --> LOAD["Load only visible warranted tiles"]
    LOAD --> ROOT
```

Remember: 3D Tiles is a bounding-volume tree with per-tile geometric error;
the engine descends only where the view needs detail, so a planet-scale
dataset streams into a browser a few tiles at a time.
