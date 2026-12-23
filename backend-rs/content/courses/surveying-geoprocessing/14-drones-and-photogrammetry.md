# Drones and photogrammetry

**Photogrammetry** extracts 3D measurements from **2D photographs**. Take
many overlapping photos of a scene from different positions, and software
can reconstruct the geometry - the same way two eyes give depth. Fly a
**drone (UAV)** on an automated grid over a site and you capture hundreds
of overlapping images in minutes, then process them into survey products.

The modern pipeline is **Structure from Motion (SfM)**: match features
across photos, solve for every camera position and a dense **3D point
cloud**, then build products:

- **Orthomosaic** - a single, geometrically corrected aerial image where
  every pixel is at true map scale (you can measure distances on it).
- **DSM / DTM** - a digital surface/terrain model of heights.
- **3D mesh and contours** - for volumes, cross-sections and inspection.

Two things control accuracy: **overlap** and **ground control**. Photos
must overlap heavily so features appear in many images, and **GCPs
(Ground Control Points)** - targets surveyed with GNSS/RTK - georeference
and scale the model.

**GSD (Ground Sampling Distance)** is the size of one image pixel on the
ground - the resolution that drives detail and accuracy:

```text
GSD = (sensor_pixel_size * flight_height) / focal_length

Example:
  sensor_pixel_size = 0.0024 mm (2.4 micron)
  focal_length      = 8.8 mm
  flight_height     = 100 m = 100000 mm
  GSD = (0.0024 * 100000) / 8.8 = 240 / 8.8 = 27.3 mm/pixel  (~2.7 cm)
```

Lower flight height -> smaller GSD -> more detail, but more photos and
flight time.

```mermaid
graph TD
    FLIGHT["Drone flight overlapping photos"] --> SFM["Structure from motion"]
    GCP["Ground control points RTK"] --> SFM
    SFM --> CLOUD["Dense 3D point cloud"]
    CLOUD --> ORTHO["Orthomosaic"]
    CLOUD --> DSM["Surface and terrain model"]
    DSM --> VOL["Volumes and contours"]
    ORTHO --> MAP["Georeferenced map"]
```

Remember: overlapping photos plus surveyed control points become a
georeferenced 3D model - a fast way to survey large or unsafe sites, with
accuracy set by **GSD** and **ground control**.
