# Antenna types

Beyond the dipole, a zoo of antenna types each suits a job — the choice trades
**gain, bandwidth, size, polarization, and cost**. A working tour:

- **Dipole / monopole** — simple, omnidirectional-in-a-plane, low gain (~2 dBi).
  Broadcast, base stations, whips. (Previous course.)
- **Yagi-Uda** — a driven dipole plus parasitic **reflector** and **directors** that
  shape a **directional** beam (~7–15 dBi). The classic rooftop **TV antenna**;
  cheap directional gain, narrowband.
- **Patch / microstrip** — a metal patch over a ground plane on a PCB. **Low-profile,
  cheap, planar**, easily arrayed; modest gain (~6–9 dBi), narrowband. Ubiquitous in
  phones, GPS, Wi-Fi, and **arrays**.
- **Horn** — a flared waveguide; **broadband**, moderate-high gain (10–25 dBi),
  clean pattern. The standard **gain reference** and feed for dishes; radar,
  measurement.
- **Parabolic reflector (dish)** — a feed at the focus of a parabola; **very high
  gain** (30–50+ dBi), pencil beam. Satellite, radio astronomy, point-to-point
  microwave. Gain ∝ aperture area / λ².
- **Helical** — a coil; naturally **circularly polarized**, good for satellite/space
  links (axial mode).
- **Loop** — small loops are **magnetic** antennas (RFID, direction finding, AM
  receive); large (≈λ) loops radiate efficiently.
- **Log-periodic** — many scaled dipoles; **very broadband** directional (the
  wide-band cousin of the Yagi).
- **Slot / aperture, Vivaldi, dielectric resonator, fractal** — specialized planar/
  wideband/miniature forms.

**How to choose** (the engineering questions):

```
Need omnidirectional coverage?   -> dipole/monopole
Cheap directional gain?          -> Yagi
Flat, cheap, arrayable (phones)? -> patch (microstrip)
Very high gain / long haul?      -> dish (or a big array)
Wide bandwidth?                  -> horn, log-periodic, spiral
Circular polarization?           -> helical (or crossed dipoles)
```

The single most important modern theme: **the patch**. Because patches are flat,
cheap, and printable, you can tile **many** of them and combine their signals — an
**array** — to synthesize **electronically steerable, high-gain** beams. That's the
foundation of phased arrays, 5G, and radar, and the subject of the rest of this
course. Most "antennas" in cutting-edge systems are really **arrays of simple
elements** — so understanding how elements **combine** is where the real power lies.
