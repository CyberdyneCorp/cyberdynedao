# Urban analytics and digital twins

Cities are where people, infrastructure and environment collide, and the
frontier of environmental geospatial modeling is the **urban digital twin**
- a living 3D replica of a city, fed by data, used to simulate and manage
it. Getting there means moving from 2D maps to 3D and from static files to
streaming.

**Urban analytics** in 2D and 2.5D already answers a lot. A DEM captures
the bare earth; a **DSM (digital surface model)** captures the tops of
buildings and trees. Their difference is object height:

```text
nDSM = DSM - DEM        # normalized height of buildings and vegetation

# a building's height comes straight from the nDSM under its footprint
building_height = zonal_mean(nDSM, footprint_polygon)
```

Vector analysis over a street and parcel network answers accessibility and
equity questions - who lives within a 10-minute walk of a park, how heat or
flooding is distributed across neighbourhoods. **PostGIS** is the standard
engine; spatial SQL does the work:

```sql
-- residential buildings within 300 m of a green space
SELECT b.id, b.height
FROM   buildings b
JOIN   parks p
  ON   ST_DWithin(b.geom, p.geom, 300)   -- geom in a metric CRS, metres
WHERE  b.use = 'residential';
```

The **3D** step needs open standards so the twin is not locked to one
viewer:

- **CityGML / CityJSON** - semantic 3D city models with levels of detail
  (LoD1 boxes up to LoD3 detailed facades).
- **3D Tiles and glTF** - OGC streaming formats that page massive city
  models into a browser (Cesium) at interactive frame rates.

A **digital twin** is more than a 3D model: it is the model **plus live
data plus simulation**. Sensors (IoT, traffic, air-quality, weather) stream
in; simulations run on top - flood inundation, solar potential per rooftop,
urban heat island, pedestrian flow - and results feed back into planning
decisions. This closes the same loop as the rest of the course: observe,
model, decide, act.

```mermaid
graph TD
    DSM["DSM minus DEM gives heights"] --> B3D["3D building models"]
    B3D --> CITY["CityJSON city model"]
    CITY --> TILES["Stream as 3D Tiles and glTF"]
    SENSORS["Live sensor feeds"] --> TWIN["Digital twin"]
    TILES --> TWIN
    TWIN --> SIM["Simulate flood heat and solar"]
    SIM --> PLAN["Planning decisions"]
```

Remember: an urban digital twin is a 3D city model served through open
streaming standards, fused with live data and simulation - the culmination
of terrain, hydrology, climate, remote sensing and hazard modeling applied
to the built environment.
