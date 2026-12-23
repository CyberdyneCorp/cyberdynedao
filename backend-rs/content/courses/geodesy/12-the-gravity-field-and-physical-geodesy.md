# The gravity field and physical geodesy

**Physical geodesy** studies the Earth's **gravity field** and how it
shapes the geoid. Because the geoid is an equipotential of gravity, you
cannot understand heights and reference surfaces without it.

The gravity you feel is the sum of **gravitational attraction** (from the
Earth's mass) and the **centrifugal effect** of rotation. On the reference
ellipsoid a smooth theoretical value called **normal gravity** is defined
by the closed **Somigliana formula**:

```text
Somigliana normal gravity on the ellipsoid (GRS80):

  gamma(phi) = gamma_e * (1 + k * sin^2(phi)) / sqrt(1 - e^2 * sin^2(phi))

  gamma_e = 9.7803267715 m/s^2   (normal gravity at the equator)
  gamma_p = 9.8321863685 m/s^2   (normal gravity at the pole)
  k       = (b*gamma_p)/(a*gamma_e) - 1 = 0.001931851353

  So gravity is about 0.5 percent stronger at the poles than the equator,
  because the poles are closer to the Earth's centre and rotation adds no
  centrifugal reduction there.
```

The real measured gravity minus this normal gravity (reduced properly) is
the **gravity anomaly** - it reveals mass excess or deficit below. The
**gravity disturbance** and anomalies feed **Stokes' integral**, the
classical way to compute the geoid undulation `N` from gravity data over
the whole Earth.

Modern practice models the field as a **spherical-harmonic expansion**.
**EGM2008** goes to degree and order 2159, resolving features down to
about 5 arc-minutes; the **GRACE** and **GOCE** satellite missions measured
the long and medium wavelengths of the field with unprecedented accuracy.

```mermaid
graph TD
    MASS["Earth mass distribution"] --> FIELD["Gravity field potential"]
    ROT["Rotation centrifugal"] --> FIELD
    FIELD --> NORMAL["Normal gravity on ellipsoid"]
    FIELD --> ANOM["Gravity anomalies mass excess"]
    ANOM --> STOKES["Stokes integral gives geoid N"]
    FIELD --> SH["Spherical harmonics EGM2008 GRACE GOCE"]
```

Remember: gravity defines the geoid, normal gravity is the smooth
ellipsoidal reference, anomalies expose hidden mass, and Stokes' integral
plus spherical harmonics turn gravity measurements into the geoid model
that heights depend on.
