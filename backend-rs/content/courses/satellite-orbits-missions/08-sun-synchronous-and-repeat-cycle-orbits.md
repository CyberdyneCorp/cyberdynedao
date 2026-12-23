# Sun-synchronous and repeat-cycle orbits

Most operational imaging satellites fly a **sun-synchronous orbit (SSO)** -
a near-polar LEO engineered so the orbital plane rotates in step with the
Earth's motion around the Sun. The payoff: the satellite crosses every
latitude at the **same local solar time** on every pass, so illumination
and shadow geometry stay consistent, which is exactly what you need to
compare images across days, seasons, and years.

The trick uses a perturbation, not a fuel-hungry maneuver. The Earth's
equatorial bulge (the **J2** term) drags the orbital plane's RAAN around
over time. Choose the altitude and inclination so that this **nodal
precession** equals one full turn per year (about **0.9856 deg/day**), and
the plane always keeps the same angle to the Sun.

Because that precession rate depends on both altitude and inclination, a
sun-synchronous orbit is **slightly retrograde** - its inclination is a bit
above 90 degrees:

```text
Required precession: d(RAAN)/dt = +0.9856 deg / day  (one turn per year)

  For a ~700 km circular orbit, the J2 relation gives:
    inclination i ~ 98.2 deg   (retrograde, above 90 deg)

  Local solar crossing time is fixed by the orbit's node,
  e.g. a "10:30 descending node" means the satellite crosses
  the equator southbound at 10:30 local mean solar time.
```

Layered on top is the **repeat cycle**: after a whole number of orbits and
days, the ground track exactly retraces itself, so the satellite re-images
the same swaths on a fixed calendar. Sentinel-2 repeats every **10 days**
per satellite (5 days with two satellites); Landsat repeats every **16
days**. Between repeats, adjacent tracks tile the globe.

```mermaid
graph TD
    J2["Earth equatorial bulge J2"] --> PREC["Nodal precession of RAAN"]
    PREC --> TUNE["Tune altitude and inclination"]
    TUNE --> SSO["Sun synchronous i near 98 deg"]
    SSO --> LST["Same local solar time each pass"]
    LST --> COMP["Consistent illumination over time"]
    SSO --> REP["Repeat cycle re images same swaths"]
```

Remember: J2 precession tuned to one turn per year gives a fixed
crossing time (consistent lighting), and the repeat cycle guarantees the
same ground gets re-imaged on a predictable schedule.
