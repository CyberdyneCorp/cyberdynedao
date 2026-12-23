# Map projections and the impossibility of a perfect map

A **map projection** is a rule - a set of equations - that turns
geographic coordinates (lat, lon) on the curved Earth into flat map
coordinates (x, y). Every digital map applies one.

Here is the hard truth: **no projection can be perfect.** A sphere has
non-zero curvature and a flat plane has zero curvature; you cannot flatten
a sphere without stretching, tearing or squashing it. This is not an
engineering limitation - it is a theorem of geometry (Gauss's *Theorema
Egregium*). Try to flatten an orange peel and it must crack or distort.

So every projection **distorts** something. The four properties a
projection might try to keep are:

- **Area** - regions keep their true relative size (**equal-area**).
- **Angle/shape** - local angles are correct, shapes look right in the
  small (**conformal**).
- **Distance** - distances from a point or along lines are true
  (**equidistant**, only ever partially).
- **Direction** - bearings from a point are true (**azimuthal**).

A projection can preserve **at most one** of area or shape, never both.
You choose a projection by deciding **which distortion you can tolerate**
for the task: a thematic map of population needs equal-area; a navigation
chart needs conformal.

```text
A projection is just two functions:
    x = f(lambda, phi)      map easting  from lon, lat
    y = g(lambda, phi)      map northing from lon, lat

Simple equirectangular (plate carree) example:
    x = R * lambda          (radians)
    y = R * phi
It is neither equal-area nor conformal - only simple.
```

```mermaid
graph TD
    GLOBE["Curved Earth lat lon"] --> PROJ["Projection equations"]
    PROJ --> MAP["Flat map x y"]
    PROJ --> COST["Must distort something"]
    COST --> AREA["Area equal area"]
    COST --> SHAPE["Shape conformal"]
    COST --> DIST["Distance equidistant"]
```

Remember: flattening a sphere always distorts. The only real question is
**what you preserve and what you sacrifice** - so pick the projection that
protects the property your map depends on.
