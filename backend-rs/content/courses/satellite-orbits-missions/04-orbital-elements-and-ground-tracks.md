# Orbital elements and ground tracks

To pin down exactly where a satellite is, you need six numbers - the
**classical (Keplerian) orbital elements**. Together they define the size
and shape of the orbit, how it is tilted in space, and where the
satellite sits along it:

- **Semi-major axis (a)** - the size of the orbit (sets the period).
- **Eccentricity (e)** - the shape, from circular (e = 0) to elongated.
- **Inclination (i)** - the tilt of the orbital plane relative to the
  equator. 0 deg is equatorial, 90 deg is polar, above 90 deg is retrograde.
- **Right ascension of the ascending node (RAAN, capital-omega)** - where
  the orbit crosses the equator going north, measured in inertial space.
- **Argument of perigee (small-omega)** - orientation of the ellipse
  within its plane.
- **True anomaly (nu)** - the satellite's position along the orbit right now.

In practice, operators distribute these as a **Two-Line Element set
(TLE)** that propagators (SGP4) turn into position and velocity:

```text
ISS (ZARYA)
1 25544U 98067A   24005.50000000  .00016000  00000-0  29000-3 0  9992
2 25544  51.6416 247.4627 0006703 130.5360 325.0288 15.49180000 12345

  line 2 fields:  inclination = 51.6416 deg
                  RAAN        = 247.4627 deg
                  eccentricity= 0.0006703  (decimal point implied)
                  mean motion = 15.4918 revs / day
```

The **ground track** is the path of the point directly beneath the
satellite (its **nadir**) traced on the Earth's surface. Because the
planet rotates eastward while the satellite orbits, each successive pass
shifts **westward**. The shift per orbit is:

```text
delta_lon = 360 deg * (T_orbit / T_earth_rotation)

  T_orbit = 98.8 min, T_earth = 1436 min (sidereal day)
  delta_lon = 360 * (98.8 / 1436) ~ 24.8 deg west per revolution
```

The maximum latitude a ground track reaches equals the orbit's
**inclination**, which is why polar-imaging missions need an inclination
near 90 degrees.

```mermaid
graph TD
    SIX["Six orbital elements"] --> A["Size a and shape e"]
    SIX --> ORI["Tilt i and node RAAN"]
    SIX --> POS["Position nu now"]
    A --> TLE["Encoded in a TLE"]
    ORI --> TLE
    POS --> TLE
    TLE --> GT["Propagate to ground track"]
    GT --> SHIFT["Each pass shifts westward"]
```

Remember: six elements fix an orbit in space, and projecting the nadir
point down gives the ground track - which marches west as Earth turns.
