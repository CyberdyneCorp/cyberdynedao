# Fusion with imagery and applications

LiDAR gives precise **geometry** but no true color and little semantic
context. **Imagery** (aerial photos, satellite, or cameras on the same
platform) gives rich **spectral** detail but no direct 3D. Fusing them
combines the strengths.

The core operation is **colorization**: project each 3D point into an
image and sample the pixel it lands on. With a calibrated camera you use
the collinearity/projection relationship:

```text
Project a 3D point into an image:
[u, v, 1]^T ~ K * [R | t] * [X, Y, Z, 1]^T

K       = camera intrinsics (focal length, principal point)
[R | t] = camera pose (rotation and translation, from GNSS/IMU)
(u, v)  = pixel the point lands on -> copy its RGB (and NIR) to the point
```

For airborne data a simpler route is **orthophoto draping**: sample an
orthorectified image at each point's (X, Y). Once points carry spectral
bands you can compute indices per point - for example **NDVI** to separate
live vegetation:

```text
NDVI = (NIR - Red) / (NIR + Red)

High NDVI + tall + multi-return  -> confident live vegetation
Low  NDVI + tall + planar        -> confident building
Fusion makes classification far more reliable than geometry alone.
```

Where this all lands - real applications:

- **Topographic mapping and contours** - national DTM/DEM programs.
- **Flood and hydrology modelling** - accurate bare-earth surfaces.
- **Forestry** - canopy height, biomass and tree counts.
- **Cities and BIM** - 3D building models, **3D Tiles/glTF** and CityGML
  for the web; **digital twins** of infrastructure.
- **Autonomous vehicles and robotics** - real-time LiDAR SLAM.
- **Corridor and utility mapping** - roads, rail, powerline clearance.
- **Archaeology** - stripping vegetation to reveal hidden structures.

```mermaid
graph TD
    LID["LiDAR geometry"] --> FUSE["Fuse and colorize"]
    IMG["Imagery spectral bands"] --> FUSE
    FUSE --> RGBPTS["Colorized classified cloud"]
    RGBPTS --> DTM["Terrain and hydrology"]
    RGBPTS --> CITY["3D city models and digital twins"]
    RGBPTS --> FOR["Forestry and biomass"]
    RGBPTS --> AV["Autonomous vehicles SLAM"]
```

Remember: LiDAR contributes geometry, imagery contributes spectrum; fused,
colorized clouds classify better and drive everything from flood models to
digital twins.
