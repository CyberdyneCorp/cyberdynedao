# Antenna measurement

A designed antenna must be **measured** to confirm its pattern, gain, impedance, and
polarization — simulation and reality always differ. Antenna metrology ties to the
Test & Measurement and Signal Integrity tracks (it's all S-parameters and
calibrated RF).

**What's measured:**

- **Input match (S11 / VSWR)** vs frequency — with a **VNA** (T&M track). Quick,
  and tells you the bandwidth and resonance. The first bench test.
- **Radiation pattern** — received signal vs angle as the antenna rotates
  (azimuth/elevation cuts, co- and cross-polarization). Yields beamwidth, side
  lobes, nulls, front-to-back ratio.
- **Gain** — typically by **comparison** to a calibrated **standard gain horn**
  (gain-transfer method), or absolute (three-antenna method).
- **Polarization**, **efficiency**, **phase center**.

**Where it's measured — the far field is the catch.** Patterns are far-field
quantities, requiring distance **≥ 2D²/λ**, which for a large/high-frequency antenna
is **huge** (tens to hundreds of metres). The solutions:

- **Far-field range** — outdoor or a large **anechoic chamber** (walls lined with
  RF-absorbing foam to suppress reflections — a "quiet zone" mimicking free space).
  Conceptually simple but needs the full far-field distance.
- **Compact Antenna Test Range (CATR)** — a precision **reflector** collimates the
  wave to create a planar (far-field-like) wavefront in a **small** chamber.
- **Near-field scanning** — measure amplitude **and phase** on a surface (planar/
  cylindrical/spherical) **close** to the antenna, then **mathematically transform**
  (FFT-based near-field-to-far-field) to get the far-field pattern. Compact,
  accurate, gives the full 3D pattern — the modern workhorse for large arrays.

**Why anechoic chambers matter:** any reflection from walls/floor/ceiling corrupts
the pattern (it's multipath, the enemy of a clean measurement); the absorber
creates a reflection-free environment, and a **shielded** chamber also blocks
outside interference (ties to EMC testing — often the same facilities).

**Practical pitfalls** (echoing T&M): the **measurement system must out-perform** the
antenna (range reflections below the side-lobe level you want to measure; positioner
accuracy; cable flexing changing phase), and **calibration** (gain standard,
VNA cal) governs accuracy. Cross-polarization and mutual coupling in arrays are
easy to get wrong.

The takeaway: measuring an antenna is **calibrated, far-field (or transformed
near-field), reflection-controlled RF metrology**. It closes the loop between
design/simulation and reality — and, like all measurement, is only as trustworthy
as its calibration and its control of the (multipath) environment.
