# Geospatial hazard mapping and monitoring

Modern engineering geology is increasingly **digital and geospatial**. A
single borehole tells you about one point; hazards act across whole
hillsides, valleys and cities. Geospatial tools let us map, predict and
watch the ground at that scale - and warn before it fails.

The digital toolkit:

- **GIS (Geographic Information System)** - the platform that layers
  geology, slope, rainfall, land use and past-failure data on a map, so
  they can be combined and analyzed together.
- **Remote sensing** - satellite and aerial imagery, and **LiDAR** that
  strips vegetation to reveal a bare-earth terrain model exposing old
  landslide scars invisible on the ground.
- **Drones and photogrammetry** - low-cost, high-resolution surveys of
  cuts, quarries and slopes, repeatable to detect change.
- **InSAR** - satellite radar interferometry that measures ground
  movement to **millimetre** precision over wide areas, catching slow
  creep before collapse.
- **IoT and ML** - in-ground sensors (piezometers for pore pressure,
  inclinometers for movement) streaming live data; machine learning
  turns rainfall and movement histories into failure predictions.

A **landslide susceptibility map** combines the controlling factors in
GIS to score each location:

```text
Susceptibility (weighted-overlay concept):
  S = w1*slope + w2*geology + w3*rainfall + w4*land_use ...
      (each factor rated, weights w sum to 1)

  Low | Moderate | High | Very high   susceptibility zones

Early-warning chain:
  sensors -> live data -> threshold (e.g. pore pressure or
  rainfall intensity) exceeded -> alert -> evacuate / restrict
```

The payoff is prediction and **early warning**: sensors feeding live data
against thresholds can trigger an alert - and an evacuation - hours
before a slope lets go, turning a disaster into a near miss. This is
where engineering geology meets the wider digital-twin and smart-monitoring
practice reshaping civil engineering.

```mermaid
graph TD
    DATA["Geology slope rainfall data"] --> GIS["GIS layers"]
    RS["Remote sensing LiDAR and InSAR"] --> GIS
    GIS --> SUSC["Susceptibility map"]
    SENS["IoT sensors piezometers"] --> LIVE["Live monitoring"]
    LIVE --> ML["Machine learning prediction"]
    SUSC --> WARN["Early warning and planning"]
    ML --> WARN
```

Remember: geospatial mapping and live monitoring extend geology from a
point to a landscape and from a snapshot to real time - the basis of
prediction and early warning.
