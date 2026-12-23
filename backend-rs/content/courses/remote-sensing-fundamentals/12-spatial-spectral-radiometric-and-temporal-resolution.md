# Spatial, spectral, radiometric and temporal resolution

Every sensor is described by **four resolutions**, and they trade against
each other - improving one usually costs another.

- **Spatial resolution** - the ground size of one pixel, the **ground
  sample distance (GSD)**. Smaller GSD sees finer detail. Landsat is 30 m,
  Sentinel-2 is 10 m, commercial satellites reach under 1 m.
- **Spectral resolution** - how many bands and how narrow. More, narrower
  bands distinguish more materials (multispectral versus hyperspectral).
- **Radiometric resolution** - how finely brightness is quantized, in
  **bits**. 8-bit stores 256 levels; 12-bit stores 4096; more bits capture
  subtle differences between dark and bright targets.
- **Temporal resolution** - the **revisit time**, how often the sensor
  images the same place. Landsat is about 16 days; Sentinel-2 is about 5
  days; geostationary weather satellites, minutes.

Spatial resolution follows directly from the optics and orbit:

```text
Ground sample distance (GSD):
  GSD = (pixel_pitch * H) / f
    pixel_pitch = detector pixel size (m)
    H = sensor altitude (m)
    f = focal length (m)

Example: pitch = 6.5 micrometers, H = 700 km, f = 0.5 m
  GSD = (6.5e-6 * 700000) / 0.5 = 9.1 m per pixel
```

Radiometric depth is just how many discrete levels the analog signal is
mapped to:

```text
Number of brightness levels = 2 ^ bits
  8-bit  -> 256 levels
  12-bit -> 4096 levels   (Landsat 8, Sentinel-2)
  16-bit -> 65536 levels
```

The trade-offs are physical: a finer GSD collects less light per pixel, so
you often widen the band (less spectral resolution) or accept a narrower
swath (less frequent revisit). Choose the sensor by which resolution your
application needs most - detail, spectra, subtle contrast, or frequent
updates.

```mermaid
graph TD
    SENSOR["Sensor design"] --> SPAT["Spatial pixel size GSD"]
    SENSOR --> SPEC["Spectral number of bands"]
    SENSOR --> RAD["Radiometric bit depth"]
    SENSOR --> TEMP["Temporal revisit time"]
    SPAT --> TRADE["Resolutions trade off"]
    SPEC --> TRADE
    RAD --> TRADE
    TEMP --> TRADE
```

Remember: spatial for detail, spectral for material, radiometric for subtle
contrast, temporal for change - you cannot maximize all four at once, so
match the sensor to the job.
