# Ground control points and georeferencing

Bundle adjustment produces a model that is internally consistent but sits
in an **arbitrary coordinate frame** at an arbitrary scale and orientation.
To make measurements mean something on Earth, the block must be tied to a
real **coordinate reference system (CRS)**.

A **Ground Control Point (GCP)** is a feature on the ground whose real-world
coordinates are known precisely (surveyed with **RTK/PPK GNSS**, often to
centimetres) and which is **visible and identifiable** in several images -
a painted target or a sharp natural feature. You mark each GCP in the
images; the software then transforms/constrains the block so those marks
land on the known coordinates.

- **GCPs** fix and check the model geometry.
- **Check points** are surveyed points held *out* of the solution and used
  only to measure the final accuracy.
- **Direct georeferencing** uses the drone's onboard **RTK/PPK** camera
  positions instead of (or with) GCPs.

Georeferencing means choosing a CRS. Common choices:

```text
    EPSG:4326   WGS84 geographic (lat, lon in degrees) - for storage
    EPSG:32633  WGS84 / UTM zone 33N (metres) - for measuring
    (projected UTM is preferred for area/distance; degrees are not metres)
```

A rigid similarity (**Helmert**) transform - rotation, translation, uniform
scale - aligns the arbitrary block to the GCPs:

```text
    [X_world]         [X_model]   [tx]
    [Y_world] = s R * [Y_model] + [ty]     7 parameters:
    [Z_world]         [Z_model]   [tz]     3 rotation, 3 translation, 1 scale
```

```mermaid
graph TD
    BLOCK["Bundle block arbitrary frame"] --> GCP["Mark GCPs in images"]
    GCP --> SURVEY["Surveyed RTK coordinates"]
    SURVEY --> TRANSFORM["Similarity transform to CRS"]
    TRANSFORM --> GEO["Georeferenced model in EPSG code"]
    GEO --> CHECK["Check points measure accuracy"]
```

Remember: SfM gives you shape; ground control gives you **scale, position,
and orientation on Earth**, plus independent check points to prove the
accuracy you claim.
