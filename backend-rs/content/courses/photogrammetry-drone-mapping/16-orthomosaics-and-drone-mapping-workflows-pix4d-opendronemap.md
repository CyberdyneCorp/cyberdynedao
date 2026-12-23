# Orthomosaics and drone mapping workflows (Pix4D, OpenDroneMap)

A raw aerial photo has **perspective distortion**: it is a central
projection, so tall objects lean, scale changes across the frame, and you
cannot measure directly on it. An **orthomosaic** fixes this. Using the DSM
and the camera poses, each pixel is reprojected to where it would appear in
a true **orthographic (map) projection** - **orthorectification** - so
every pixel has a constant, correct scale. The rectified images are then
**mosaicked and colour-balanced** into one seamless map you can measure on
directly, exported as a georeferenced **GeoTIFF**.

The full drone mapping workflow ties the whole course together:

1. **Plan the flight** - a grid mission with 75% front / 65% side overlap
   at a height set by the target GSD.
2. **Capture** - nadir (and oblique for 3D) images, logging GNSS/IMU;
   place and survey GCPs.
3. **SfM + bundle adjustment** - align images, refine IO/EO, sparse cloud.
4. **Georeference** - mark GCPs, transform to the project CRS.
5. **Dense matching** - MVS dense point cloud.
6. **DSM / DTM** - rasterise and ground-filter.
7. **Orthomosaic** - orthorectify against the DSM and mosaic.
8. **Deliver** - GeoTIFF ortho + DSM/DTM, LAS/LAZ cloud, textured mesh.

Two standard software stacks run this pipeline:

```text
    Pix4D        commercial (Pix4Dmapper / cloud); polished, GCP tools
    OpenDroneMap open source (ODM / WebODM); CLI + web; free, scriptable
    Both output: georeferenced orthomosaic, DSM, DTM, dense cloud, mesh
```

A minimal OpenDroneMap run is a single command over a folder of images:

```python
# Run OpenDroneMap on a folder of drone images (produces ortho + DSM + DTM)
import subprocess

subprocess.run([
    "docker", "run", "-ti", "--rm",
    "-v", "/data/project:/datasets/code",
    "opendronemap/odm",
    "--project-path", "/datasets",
    "--dsm", "--dtm", "--orthophoto-resolution", "5",  # 5 cm/px ortho
])
```

```mermaid
graph LR
    PLAN["Plan flight and overlap"] --> CAPTURE["Capture images and GCPs"]
    CAPTURE --> SFM["SfM and bundle adjustment"]
    SFM --> GEOREF["Georeference to CRS"]
    GEOREF --> DENSE["Dense point cloud"]
    DENSE --> MODELS["DSM and DTM"]
    MODELS --> ORTHO["Orthomosaic GeoTIFF"]
```

Remember: an orthomosaic is a distortion-free, measurable map made by
orthorectifying every image against the DSM and stitching the results.
Pix4D and OpenDroneMap automate the entire chain - camera geometry, SfM,
bundle adjustment, ground control, dense matching, surfaces - into a
repeatable button-press that turns a folder of drone photos into
survey-grade geospatial products.
