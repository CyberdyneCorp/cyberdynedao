# From 2D maps to 3D globes

A **2D web map** (think a slippy map in Web Mercator, **EPSG:3857**) is a
plane. It is fast, simple, and perfect for street-level navigation, but it
pays a price: Web Mercator badly inflates area near the poles - Greenland
looks the size of Africa though it is about a fourteenth as large. Any flat
map must distort **area, angle, or distance**; you only choose which.

A **3D globe** renders the Earth as a curved surface, typically the **WGS84
ellipsoid** (**EPSG:4979** for 3D geographic coordinates), and lets the
camera orbit and tilt in space. Nothing is forced flat, so there is no
projection distortion; instead the challenge becomes *drawing a sphere-like
body efficiently and streaming enough detail to fill the screen*.

Key differences the rest of the course builds on:

- **Coordinates** - 2D maps work in projected metres (x, y); a globe works
  in geographic **longitude, latitude, height** and, internally, in 3D
  **Cartesian** metres from the Earth's centre (ECEF - a later lesson).
- **The third dimension** - a globe can show real **terrain elevation** and
  **3D structures** (buildings, models), not just a top-down picture.
- **The camera** - instead of pan and zoom on a plane, you have a full 3D
  camera with position, orientation, and field of view.
- **Level of detail** - you cannot load the whole planet at full resolution;
  detail must **stream** based on where the camera looks.

A simple decision of when each shines:

```text
Flat 2D map (EPSG:3857):  turn-by-turn, thematic choropleths, quick embeds
3D globe   (WGS84):       terrain, cityscapes, flight paths, global context,
                          anything where elevation or planetary scale matters
```

```mermaid
graph LR
    EARTH["Curved Earth WGS84"] --> FLAT["Project to a plane"]
    FLAT --> MAP2D["2D map with distortion"]
    EARTH --> GLOBE["Render as a 3D globe"]
    GLOBE --> NODIST["No projection distortion"]
    GLOBE --> TERR["Real terrain and 3D structures"]
    GLOBE --> STREAM["Stream detail by view"]
```

Remember: a flat map trades truth for simplicity; a 3D globe keeps the
geometry honest and trades it for the harder problems of streaming and 3D
rendering - which the tools in this course solve.
