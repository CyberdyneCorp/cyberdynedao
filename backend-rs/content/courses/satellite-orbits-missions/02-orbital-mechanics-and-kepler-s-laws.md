# Orbital mechanics and Kepler's laws

A satellite in orbit is in continuous **free fall**: gravity pulls it
toward Earth while its forward velocity carries it past, so it keeps
falling around the planet instead of into it. To first order this is the
**two-body problem** - one small satellite orbiting a much larger Earth -
and its solution is described by **Kepler's three laws**.

- **First law** - the orbit is an **ellipse** with Earth at one focus. The
  closest point is **perigee**, the farthest is **apogee**.
- **Second law** - a line from Earth to the satellite sweeps **equal areas
  in equal times**, so the satellite moves fastest at perigee and slowest
  at apogee.
- **Third law** - the orbital period squared is proportional to the
  semi-major axis cubed. This is the equation you use constantly.

For a circular orbit at altitude **h** above an Earth of radius
**R = 6378 km**, the orbital radius is **a = R + h**, and the period is:

```text
T = 2 * pi * sqrt( a^3 / mu )

  mu (Earth GM) = 398600 km^3 / s^2
  R (equatorial radius) = 6378 km

Example: h = 700 km (a typical LEO EO altitude)
  a = 6378 + 700 = 7078 km
  T = 2 * pi * sqrt(7078^3 / 398600)
  T = 5926 s  ~ 98.8 minutes per revolution
  revolutions per day = 86400 / 5926 ~ 14.6
```

That ~99 minute period and ~14-15 revolutions per day is why low-orbit
observation satellites circle the Earth many times daily, each pass
shifted west as the planet rotates beneath them (the next lesson).

Orbital **velocity** for a circular orbit is `v = sqrt(mu / a)`, about
7.5 km/s at 700 km. Higher orbits are slower and have longer periods -
the trade at the heart of choosing an orbit.

```mermaid
graph LR
    GRAV["Gravity pulls inward"] --> FALL["Continuous free fall"]
    VEL["Forward velocity"] --> FALL
    FALL --> ELL["Elliptical orbit"]
    ELL --> PER["Perigee is fastest"]
    ELL --> APO["Apogee is slowest"]
    ELL --> T3["Period from semi major axis"]
```

Remember: an orbit is falling that keeps missing the ground, and Kepler's
third law ties altitude directly to period - bigger orbit, longer trip.
