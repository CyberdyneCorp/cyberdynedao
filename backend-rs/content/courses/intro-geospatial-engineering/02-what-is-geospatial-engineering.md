# What is geospatial engineering

**Geospatial engineering** is a blend of several older disciplines, all
concerned with the same question: **where is something, and what does that
location tell us?** No single field owns it - the strength is in the
combination.

The disciplines it draws on:

- **Geodesy** - the science of the Earth's exact size and shape, and the
  reference frames we measure position against.
- **Surveying** - measuring precise positions and boundaries on the ground.
- **Cartography** - the design of maps: projection, symbology, and how to
  communicate spatial information clearly.
- **Remote sensing** - observing the Earth from a distance using satellites,
  aircraft, and drones.
- **Geographic Information Systems (GIS)** - software to store, query, and
  analyze spatial data.
- **Photogrammetry** - deriving measurements and 3D models from overlapping
  images.
- **Software and data engineering** - the pipelines, databases, and cloud
  that make all of it scale.

A useful way to think about the output: geospatial work almost always
answers one of a few questions - **where** something is, **what** is at a
place, **how** places relate, and **how they change** over time.

```mermaid
graph TD
    GEO["Geospatial engineering"] --> GD["Geodesy the Earth shape"]
    GEO --> SV["Surveying ground positions"]
    GEO --> RS["Remote sensing from a distance"]
    GEO --> GIS["GIS store query analyze"]
    GEO --> CT["Cartography map design"]
    GEO --> SW["Software and data engineering"]
```

A tiny example of the core idea - a place is a location plus attributes:

```json
{
  "type": "Feature",
  "geometry": { "type": "Point", "coordinates": [-122.4194, 37.7749] },
  "properties": { "name": "San Francisco", "population": 815000 }
}
```

Remember: geospatial engineering is not one skill - it is the disciplined
combination of measuring, observing, modeling, and analyzing location.
