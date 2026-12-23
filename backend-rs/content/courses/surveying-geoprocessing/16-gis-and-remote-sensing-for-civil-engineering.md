# GIS and remote sensing for civil engineering

A **GIS (Geographic Information System)** stores, analyzes and displays
data that has a **location**. Every feature carries geometry *and*
attributes, organized in **layers** you overlay and query. Two data
models:

- **Vector** - points, lines and polygons (a manhole, a road centerline,
  a lot boundary), each with an attribute table.
- **Raster** - a grid of cells, each holding a value (elevation in a DTM,
  reflectance in a satellite image, land-use class).

**Remote sensing** feeds the GIS: measuring the surface from a distance
with satellites or aircraft. Sensors record energy in several **spectral
bands**, and combining bands reveals things the eye cannot - vegetation
health, water, bare soil, urban surfaces. A classic index is the **NDVI**:

```text
NDVI = (NIR - RED) / (NIR + RED)

  NIR = near-infrared reflectance, RED = red reflectance
  Range: -1 to +1;  high (~0.6-0.9) = healthy vegetation,
  near 0 = bare soil/rock, negative = water

Example: NIR = 0.50, RED = 0.10
  NDVI = (0.50 - 0.10) / (0.50 + 0.10) = 0.40 / 0.60 = 0.67  (vegetated)
```

For civil engineering, GIS is where surveying pays off: **route selection**
for roads and pipelines, **flood and drainage** analysis on a DTM,
**site suitability** by overlaying slope, soil, zoning and access, and
**asset management** of a utility network. Analysis often stacks layers -
a **suitability overlay** scores each cell from several criteria - and
increasingly links to **BIM** and **digital twins** so the design and the
real terrain share one coordinated model.

```mermaid
graph TD
    RS["Remote sensing imagery"] --> RAST["Raster layers"]
    SURVEY["Survey and GNSS data"] --> VECT["Vector layers"]
    RAST --> GIS["GIS database"]
    VECT --> GIS
    GIS --> OVER["Overlay and suitability analysis"]
    OVER --> ROUTE["Route selection"]
    OVER --> FLOOD["Flood and drainage"]
    OVER --> BIM["Link to BIM and digital twin"]
```

Remember: GIS turns located data into **decisions** - overlay the layers,
run the analysis, and the survey becomes route choices, flood maps and a
managed asset base. It is the destination of the whole surveying pipeline.
