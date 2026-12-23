# Geodesy

Every map, GPS fix, cadastral boundary and satellite image rests on a
quiet assumption: that we agree on **where things are** and **on what
surface we measure them**. Geodesy is the science that supplies that
agreement. It measures the Earth's shape, size and gravity field, and
defines the reference frames and datums that turn raw measurements into
coordinates everyone can share.

The approach here is **concrete**: every lesson explains one idea
directly, shows it with a real formula, coordinate example or short
computation, and draws the idea as a diagram. After each lesson there is a
short quiz; at the end, a final quiz covers the whole course.

What you will build understanding for, in order:

1. **The shape of the Earth** - geoid, ellipsoid and reference surfaces
2. **Geodetic datums** - WGS84, SIRGAS, NAD83
3. **Coordinate types** - geodetic, geocentric and cartesian
4. **Coordinate transformations** - Helmert and seven-parameter
5. **Heights** - ellipsoidal, orthometric and the geoid undulation
6. **The gravity field** - physical geodesy
7. **Reference frames and plate motion** - ITRF
8. **Network adjustment** - least squares

This is the backbone of geospatial engineering. Get the reference
surfaces and datums right and everything downstream - GIS, remote
sensing, surveying, GNSS - lines up. Get them wrong and you get the
classic several-hundred-metre datum shift.
