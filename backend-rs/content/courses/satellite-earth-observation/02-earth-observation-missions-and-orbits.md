# Earth observation missions and orbits

An Earth observation mission is a marriage of a **sensor** and an
**orbit**. The sensor decides *what* you see; the orbit decides *when* and
*where* you see it. Every design is a trade-off between four properties you
can never maximise at once:

- **Spatial resolution** - the ground size of one pixel (10 m for Sentinel-2,
  30 cm for a Maxar tasking).
- **Temporal resolution (revisit)** - how often the same spot is imaged
  again (5 days for Sentinel-2, daily for Planet).
- **Spectral resolution** - how many and how narrow the wavelength bands.
- **Swath width** - how wide a strip each pass covers. Wide swath buys fast
  revisit; narrow swath buys fine detail.

Most imaging satellites fly a **Sun-synchronous orbit (SSO)**: a low Earth
orbit near 700 to 800 km, inclined so the orbital plane precesses to keep a
**fixed local solar time** at every pass. That means consistent illumination
- a scene at 10:30 local time always has similar shadows, which matters for
comparing images across dates. **Geostationary** weather satellites do the
opposite: they sit at 35786 km over the equator and stare at one hemisphere
continuously.

Sensors split into two families. **Passive** sensors record reflected
sunlight or emitted heat (optical, multispectral, thermal) and are blocked
by cloud and darkness. **Active** sensors carry their own illumination -
**Synthetic Aperture Radar (SAR)** sends microwaves and images day or night,
through cloud.

```mermaid
graph TD
    MISSION["Earth observation mission"] --> SENSOR["Sensor"]
    MISSION --> ORBIT["Orbit"]
    SENSOR --> PASSIVE["Passive optical and thermal"]
    SENSOR --> ACTIVE["Active radar and lidar"]
    ORBIT --> SSO["Sun synchronous low orbit"]
    ORBIT --> GEO["Geostationary weather"]
    SSO --> REVISIT["Fixed local time and revisit"]
```

A useful rule of thumb for how many pixels wide a swath is:

```text
pixels_across_track = swath_width / ground_sample_distance
Sentinel-2:  290000 m / 10 m  = 29000 pixels across a 290 km swath
```

Remember: there is no best satellite, only the best trade-off for a
question. Fine detail, fast revisit, wide coverage - pick the two that
matter and accept the third.
