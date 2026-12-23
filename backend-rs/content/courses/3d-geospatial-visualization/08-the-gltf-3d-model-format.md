# The glTF 3D model format

To place a building, a vehicle, or a sensor model on the globe you need a
**3D model format**. **glTF** (GL Transmission Format), from the Khronos
Group, is the standard - often called the **"JPEG of 3D"** because it is a
compact, runtime-ready format that GPUs and engines load directly, with no
heavy conversion. Cesium, three.js, Babylon.js, Unreal, and browsers all
read it.

A glTF asset describes a **scene graph** - a tree of **nodes**, each with a
transform, referencing **meshes** (geometry), **materials** (how surfaces
look, using **PBR** - physically based rendering), **textures**, and
optionally **animations** and **skins**. The geometry itself lives in
compact **binary buffers** rather than verbose text.

The JSON is human-readable at the top level:

```json
{
  "asset": { "version": "2.0", "generator": "cyberdyne-exporter" },
  "scene": 0,
  "scenes": [{ "nodes": [0] }],
  "nodes": [
    { "mesh": 0, "translation": [0, 0, 0], "name": "sensor_tower" }
  ],
  "meshes": [
    { "primitives": [{ "attributes": { "POSITION": 1, "NORMAL": 2 },
                       "indices": 0, "material": 0 }] }
  ],
  "materials": [
    { "pbrMetallicRoughness": { "baseColorFactor": [0.6, 0.6, 0.65, 1.0],
                                 "metallicFactor": 0.9, "roughnessFactor": 0.4 } }
  ]
}
```

Two packagings you will meet:

- **.gltf** - the JSON plus separate `.bin` buffers and image files.
- **.glb** - a single binary file bundling the JSON, buffers, and textures.
  Preferred for the web: one request, no missing-asset surprises.

Why glTF fits geospatial work specifically:

- **Runtime-ready** - it maps almost directly onto what the GPU needs, so it
  loads fast (the whole point of a streaming globe).
- **PBR materials** - surfaces respond to lighting consistently across
  engines, so a model looks right under the globe's sun position.
- **It is the leaf of 3D Tiles** - a 3D Tiles tileset (next lesson) is, at
  the bottom, a tree of glTF content. Learn glTF and you understand what 3D
  Tiles actually stream.
- **Compression** - **Draco** (geometry) and **KTX2/Basis** (textures) shrink
  assets dramatically for delivery.

```mermaid
graph TD
    GLTF["glTF asset"] --> SCENE["Scene graph nodes"]
    SCENE --> MESH["Meshes geometry"]
    SCENE --> MAT["PBR materials"]
    MESH --> BUF["Binary buffers"]
    MAT --> TEX["Textures"]
    GLTF --> ANIM["Animations optional"]
    BUF --> GPU["Loaded straight by the GPU"]
    TEX --> GPU
```

Remember: glTF is the compact, runtime-ready model format the GPU loads
directly - the building block that 3D Tiles streams to fill a whole city.
