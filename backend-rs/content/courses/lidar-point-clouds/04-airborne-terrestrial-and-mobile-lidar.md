# Airborne, terrestrial and mobile LiDAR

The same ranging physics is deployed from very different platforms, and
the platform decides coverage, density and accuracy.

- **Airborne LiDAR (ALS)** - a scanner in a plane or drone sweeps the beam
  side to side while flying forward, mapping wide areas from above. It is
  the standard for terrain, forestry and flood mapping. Point density is
  modest (often 1-30 points per square metre); it sees roofs and canopy
  tops well.
- **Terrestrial LiDAR (TLS)** - a tripod-mounted scanner spins to capture
  an extremely dense, precise scan from a fixed station. Used for
  buildings, heritage and detailed surveys. Multiple scans from different
  stations are **registered** together into one cloud.
- **Mobile LiDAR (MLS)** - a scanner on a car, train or boat maps
  corridors (roads, rail, coastline) at driving speed, dense along the
  route.

Turning raw ranges into geographic points needs **georeferencing**. The
scanner only knows range and beam angle; to place a point on the Earth it
combines that with the sensor's position and orientation, measured by
**GNSS** (a GPS receiver, often RTK/PPK corrected) and an **IMU** (inertial
measurement unit) tracking roll, pitch and yaw. This fusion is
**direct georeferencing**.

```text
Point position = Sensor position (GNSS)
               + Rotation (IMU roll, pitch, yaw)
               applied to the beam vector (range R, scan angle theta)

Any error in aircraft attitude is amplified by the range:
horizontal error ~= R * sin(attitude error in radians)
e.g. R = 1000 m, attitude error 0.01 deg -> ~0.17 m on the ground
```

```mermaid
graph TD
    ALS["Airborne scanner"] --> GEO["Direct georeferencing"]
    TLS["Terrestrial scanner"] --> REG["Register scan stations"]
    MLS["Mobile scanner"] --> GEO
    GNSS["GNSS position"] --> GEO
    IMU["IMU orientation"] --> GEO
    GEO --> PTS["Georeferenced points WGS84 or UTM"]
    REG --> PTS
```

Remember: the platform sets the trade between area and density, and every
airborne or mobile point is only as accurate as the GNSS and IMU that
place it - attitude errors grow with range.
