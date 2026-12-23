# The geospatial data lifecycle

Raw pixels and coordinates are not answers. Geospatial work follows a
**lifecycle** that turns observations into decisions - and each stage adds
value (and can add error if skipped).

The stages:

1. **Acquisition** - collect the data (task a satellite, fly a drone, run a
   GNSS survey, pull an open archive).
2. **Pre-processing** - make it usable: **georeferencing** (giving pixels
   real-world coordinates), correcting for atmosphere and terrain,
   removing clouds, and reprojecting to a common CRS.
3. **Storage and management** - organize it in a spatial database
   (**PostGIS**), a file store, or a cloud data cube, with metadata so it
   can be found again.
4. **Analysis** - the actual question: overlay layers, compute indices,
   classify land cover, detect change, run a model.
5. **Visualization** - communicate the result as a map, dashboard, or 3D
   scene.
6. **Decision** - act: route a truck, issue an alert, plan a field, direct
   a response.

A tiny analysis example - a spatial query in **PostGIS** finding every
school within 500 meters of a flood zone:

```sql
SELECT s.name
FROM schools s
JOIN flood_zones f
  ON ST_DWithin(s.geom, f.geom, 500);   -- 500 meters
```

```mermaid
graph LR
    ACQ["Acquisition"] --> PRE["Pre-processing georeference and correct"]
    PRE --> STORE["Storage and management"]
    STORE --> ANALYZE["Analysis"]
    ANALYZE --> VIS["Visualization"]
    VIS --> DECIDE["Decision and action"]
    DECIDE --> ACQ
```

Two ideas make the lifecycle trustworthy: **provenance** (track where each
dataset came from and how it was processed) and **fitness for purpose**
(3 m imagery is fine for regional land cover but useless for property
boundaries). The lifecycle also loops - decisions raise new questions,
which drive the next acquisition.

Remember: value is created by moving data along the lifecycle - and the
answer is only as good as the weakest stage.
