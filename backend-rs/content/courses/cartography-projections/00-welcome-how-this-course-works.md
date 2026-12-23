# Cartography and Map Projections

The Earth is (nearly) a sphere, but maps and screens are flat. Turning
one into the other is the oldest problem in geospatial work, and getting
it wrong is the most common source of "my layers do not line up" bugs.
This course gives you the whole picture: where coordinates come from, why
no flat map can be perfect, how the standard projections trade one kind
of accuracy for another, and how the **EPSG** registry lets tools agree
on what a coordinate means.

The approach is **small and concrete**: every lesson explains one idea
directly, shows it with a real coordinate or a short PROJ/GDAL example,
and draws the idea as a diagram. After each lesson there is a short quiz;
at the end, a final quiz covers the whole course.

What you will build understanding for, in order:

1. **Coordinate systems** - latitude, longitude, and the shape of the Earth
2. **Why a perfect map is impossible** - the sphere will not flatten
3. **Projection families** - cylindrical, conic, azimuthal
4. **Mercator, UTM and Web Mercator** - the projections you meet daily
5. **Distortion** - scale, area, angle, and Tissot's indicatrix
6. **Coordinate reference systems and EPSG** - the registry that ties it together
7. **Scale, generalization and symbolization** - making a readable map
8. **Reprojecting in practice** - GDAL and PROJ on real data

This is the foundation. Once projections and CRS click, the rest of GIS -
remote sensing, spatial databases, web maps - stops fighting you.
