# Projection families: cylindrical, conic, azimuthal

Most projections come from imagining the Earth's surface projected onto a
**developable surface** - a shape you *can* unroll flat without
distortion: a cylinder, a cone, or a plane. This gives three big families,
each faithful along the line or point where the surface touches the globe
(the **standard line** or standard parallel) and worse as you move away.

- **Cylindrical** - wrap a cylinder around the globe, usually touching at
  the equator. Meridians become straight vertical lines. Good for the
  **tropics and world maps**; distortion grows badly toward the poles.
  (Mercator, Web Mercator, Plate Carree.)
- **Conic** - set a cone over the globe, touching along one or two
  **standard parallels** in the mid-latitudes. Excellent for **mid-latitude
  regions wider east-west than north-south** - the USA, Europe. (Albers
  equal-area, Lambert conformal conic.)
- **Azimuthal (planar)** - touch a flat plane at a single point. All
  directions from that centre point are true. Ideal for the **poles** or
  for centring on one location. (Stereographic, orthographic, azimuthal
  equidistant.)

Each surface can also be **tangent** (touching along one line/point) or
**secant** (slicing through, touching along two lines) - secant spreads
the distortion more evenly across the mapped band.

```text
Match the family to the region shape:
    world / tropics, equator band  -> cylindrical
    mid-latitude, wide E-W country -> conic (2 standard parallels)
    polar region / point-centred   -> azimuthal
```

```mermaid
graph TD
    GLOBE["Globe"] --> CYL["Cylinder touches equator"]
    GLOBE --> CON["Cone touches mid latitudes"]
    GLOBE --> AZ["Plane touches one point"]
    CYL --> CYLU["World and tropics maps"]
    CON --> CONU["Mid latitude regions"]
    AZ --> AZU["Polar and point centred maps"]
```

Remember: cylinder for the equator band and world maps, cone for
mid-latitude regions, plane for the poles or a chosen centre. Pick the
family whose faithful zone matches where your data lives.
