# Watersheds and hydrographs

A **watershed** (catchment, drainage basin) is the area of land that
drains to a common outlet. Its boundary is the **drainage divide** - the
ridgeline separating flow that goes one way from flow that goes the
other. Everything in hydrologic design is defined *for a watershed at a
point*: the outlet where you want the flow.

A watershed's shape and character control how it responds to rain. Key
descriptors:

- **Area (A)** - the biggest single control on flow volume.
- **Time of concentration (tc)** - time for water to travel from the
  hydraulically most distant point to the outlet. Longer tc means a
  slower, flatter response.
- **Slope, land use, and drainage density** - steep, paved, well-drained
  basins respond fast and peaky; flat, vegetated, porous basins respond
  slow and muted.

The response is drawn as a **hydrograph**: discharge Q at the outlet
plotted against time. A storm produces a **rising limb**, a **peak**, and
a longer **falling (recession) limb** as storage drains:

```mermaid
graph LR
    RAIN["Storm rainfall"] --> BASIN["Watershed storage and travel"]
    BASIN --> RISE["Rising limb"]
    RISE --> PEAK["Peak discharge"]
    PEAK --> FALL["Falling recession limb"]
    FALL --> BASE["Baseflow from groundwater"]
```

A powerful idea is the **unit hydrograph**: the hydrograph produced by
**one unit of runoff** (say 1 cm) falling uniformly over the basin in a
set duration. Because the basin response is treated as **linear**, you
scale and add unit hydrographs to build the response to any storm.

**Worked example - runoff volume under a hydrograph.** A storm hydrograph
has a roughly triangular direct-runoff shape: peak 12 m3/s, total base
time 6 hours. Estimate the runoff volume and its depth over a 20 km2
basin.

```text
Triangle volume = 0.5 * base * height
  base = 6 hr = 6 * 3600 s = 21600 s
  Volume = 0.5 * 21600 s * 12 m3/s = 129600 m3

Runoff depth = Volume / Area
  Area = 20 km2 = 20e6 m2
  depth = 129600 / 20e6 = 0.00648 m = 6.5 mm

So this storm produced about 6.5 mm of direct runoff over the basin.
```

Remember: the watershed converts a rainfall input into a streamflow
output, and the hydrograph is that output over time. Area sets the
volume; time of concentration and basin character set the shape.
