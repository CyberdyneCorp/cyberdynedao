# Spatial relationships and topology

**Topology** is the study of how geometries relate in space -
relationships that stay true regardless of the exact coordinates:
adjacency, containment, connectivity. GIS answers spatial questions by
testing **spatial predicates** between geometries.

The core predicates (each returns true or false):

- **Intersects** - the geometries share any point at all.
- **Contains / Within** - one geometry fully encloses the other.
- **Touches** - they share only a boundary, not an interior.
- **Overlaps** - interiors partially coincide but neither contains the
  other.
- **Disjoint** - they share nothing.
- **Crosses** - e.g. a road line crossing a river line.

These are formalised by the **DE-9IM** model, which classifies the
intersection of two geometries' interiors, boundaries and exteriors.

```python
import geopandas as gpd

cities = gpd.read_file("cities.gpkg")     # points
regions = gpd.read_file("regions.gpkg")   # polygons

# which region contains each city? relies on the 'within' predicate
tagged = gpd.sjoin(cities, regions, predicate="within")
```

The same predicates power spatial SQL in PostGIS:

```sql
-- count the cities inside each region
SELECT r.name, COUNT(c.*) AS n_cities
FROM regions r
JOIN cities c ON ST_Contains(r.geom, c.geom)
GROUP BY r.name;
```

**Topological correctness** also matters when editing: shared borders of
adjacent polygons must line up exactly, with no **slivers** (thin gaps) or
overlaps. GIS tools enforce **topology rules** ("must not overlap", "must
not have gaps") to keep a dataset clean.

```mermaid
graph TD
    A["Geometry A"] --> PRED["Spatial predicate"]
    B["Geometry B"] --> PRED
    PRED --> INT["Intersects"]
    PRED --> CON["Contains or within"]
    PRED --> TCH["Touches"]
    PRED --> DIS["Disjoint"]
    PRED --> DE9["DE-9IM matrix"]
```

Remember: spatial predicates (intersects, contains, touches, disjoint)
are how GIS reasons about relationships; DE-9IM is the formal model
underneath, and topology rules keep shared boundaries clean.
