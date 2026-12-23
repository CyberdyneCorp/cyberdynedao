
# The graphic language: views and projection

An engineering drawing is a precise, standardized **language**. A 3D object is
flattened onto a 2D sheet by **projection**: rays from the object strike a
projection plane. In **orthographic projection** the rays are parallel and
perpendicular to the plane, so each view shows true shape and size with no
perspective distortion.

The two world standards differ only in *arrangement*. In **third-angle**
projection (ASME, North America) each view sits on the side it is seen from — the
top view is above the front. In **first-angle** projection (ISO, most of the
world) the object is imagined between observer and plane, so the top view falls
below the front. A symbol in the title block declares which is used.

A point projects at distance equal to its coordinate along the viewing axis. For
an observer looking along $z$, a 3D point $(x,y,z)$ maps to the planar point
$(x,y)$ — depth $z$ is simply discarded:

```plot
{"title": "Orthographic projection: image height vs object height (1:1, no distortion)", "xLabel": "object height (mm)", "yLabel": "projected height (mm)", "xRange": [0, 50], "yRange": [0, 50], "grid": true, "functions": [{"expr": "x", "label": "orthographic (parallel rays)", "color": "#2563eb"}, {"expr": "x*0.7", "label": "perspective (foreshortened)", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  OBJ["3D object"] --> PROJ["Projection onto plane"]
  PROJ --> O["Orthographic - parallel rays, true size"]
  PROJ --> P["Perspective - converging rays, foreshortened"]
  O --> ANG{"View arrangement"}
  ANG --> FA["First-angle - ISO"]
  ANG --> TA["Third-angle - ASME"]
```

**Next:** the standardized line types that carry meaning on every drawing.
