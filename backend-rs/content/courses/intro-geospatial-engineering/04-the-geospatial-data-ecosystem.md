# The geospatial data ecosystem

Geospatial data comes from many sensors, each with a different trade-off
between **coverage**, **resolution**, and **update frequency**. Knowing
the sources is half of choosing the right data for a job.

The main sources:

- **Satellites** - observe the whole planet repeatedly. Public missions
  like **Landsat** (NASA/USGS, 30 m, ~16-day revisit) and **Sentinel**
  (ESA Copernicus, 10-20 m, ~5-day revisit) provide free imagery;
  commercial providers like **Planet** and **Maxar** offer daily or
  sub-meter imagery.
- **Aircraft and drones (UAVs)** - fly low for very high resolution over a
  small area, on demand. Ideal for surveying a construction site or a
  field down to centimeters.
- **GNSS receivers** - Global Navigation Satellite Systems (GPS, Galileo,
  GLONASS, BeiDou) give a device its own position on the Earth.
- **LiDAR** - laser scanners (airborne or terrestrial) that measure
  distance directly, producing dense 3D **point clouds**.
- **Ground and IoT sensors** - weather stations, traffic sensors, phones -
  huge volumes of location-tagged measurements.

A rough comparison of imaging sources:

```text
Source        Resolution     Coverage        Revisit
Landsat 8/9   30 m           global          ~16 days
Sentinel-2    10-20 m        global          ~5 days
Planet Dove   ~3 m           global          daily
Maxar         ~0.3 m         tasked          on demand
Drone         1-5 cm         small area      on demand
```

```mermaid
graph TD
    SAT["Satellites global repeat"] --> DATA["Geospatial data"]
    DRONE["Drones high resolution local"] --> DATA
    GNSS["GNSS device position"] --> DATA
    LIDAR["LiDAR 3D point clouds"] --> DATA
    IOT["Ground and IoT sensors"] --> DATA
    DATA --> USE["Analysis and decisions"]
```

The trade-off to internalize: **you rarely get high resolution, wide
coverage, and frequent updates all at once** - you pick the sources that
match the question, and often combine them.
