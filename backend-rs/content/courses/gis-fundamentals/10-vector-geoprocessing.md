# Vector geoprocessing

**Geoprocessing** transforms geometries to produce new layers. Four
operations do most of the everyday work:

- **Buffer** - grow a zone of a given distance around features. A 500 m
  buffer around schools finds everything within walking distance. Distance
  is in the CRS units, so buffer in a **projected CRS (metres)**, not in
  degrees.
- **Clip** - cut one layer to the boundary of another (a cookie cutter):
  keep only the roads that fall inside a study area.
- **Dissolve** - merge features that share an attribute value into one
  geometry: dissolve counties into their states.
- **Spatial join** - attach attributes from one layer to another based on
  a spatial predicate (which region each point falls in), rather than a
  shared key.

```python
import geopandas as gpd

schools = gpd.read_file("schools.gpkg").to_crs(32723)   # UTM, metres
roads = gpd.read_file("roads.gpkg").to_crs(32723)

near = schools.buffer(500)                 # 500 m zones
zones = gpd.GeoDataFrame(geometry=near, crs=32723)

roads_in = gpd.clip(roads, zones)          # roads within the zones
by_type = roads.dissolve(by="road_class")  # merge by class

# spatial join: which zone does each accident fall in?
acc = gpd.read_file("accidents.gpkg").to_crs(32723)
joined = gpd.sjoin(acc, zones, predicate="within")
```

A frequent full task chains them: *buffer* the schools, *clip* the road
network to those buffers, then *spatial-join* accident points to count how
many happened near each school. That chain is a **geoprocessing model**.

```mermaid
graph LR
    SCH["Schools points"] --> BUF["Buffer 500 m"]
    BUF --> CLP["Clip roads to zones"]
    RD["Roads"] --> CLP
    CLP --> SJ["Spatial join accidents"]
    ACC["Accidents"] --> SJ
    SJ --> OUT["Counts per zone"]
```

Remember: buffer creates proximity zones, clip cuts to an area, dissolve
merges by attribute, and spatial join transfers attributes by location -
and you must work in a metric CRS for distances and areas to be correct.
