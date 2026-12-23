# LiDAR and Point Clouds

**LiDAR** (Light Detection and Ranging) measures distance by timing pulses
of laser light. Sweep that beam across a landscape from a plane, a tripod
or a moving vehicle and you capture the shape of the world as a **point
cloud** - millions to billions of 3D points, each with a position and
extra attributes. This course takes you from the physics of a single
range measurement to classifying whole clouds and deriving terrain models
and features from them.

The approach is **advanced but concrete**: every lesson explains one idea
directly, shows it with a real formula or a short PDAL/LAStools/Open3D
snippet, and draws the idea as a diagram. After each lesson there is a
short quiz; at the end, a final quiz covers the whole course.

What you will build understanding for, in order:

1. **LiDAR principles and ranging** - how a time-of-flight measurement works
2. **Airborne, terrestrial and mobile LiDAR** - the platforms and their geometry
3. **The LAS and LAZ formats** - how point clouds are stored and compressed
4. **Filtering and noise removal** - cleaning the raw cloud
5. **Ground classification and DTM extraction** - separating bare earth
6. **Feature extraction** - buildings, vegetation and powerlines
7. **Point cloud tools** - PDAL, LAStools and Open3D
8. **Fusion with imagery and applications** - colorized clouds and use cases

This is the map. Each stage builds on the last: you cannot classify a
cloud you have not cleaned, or extract terrain from points you cannot
read. Ground everything in real practice - WGS84 and UTM coordinates,
EPSG codes, the ASPRS LAS standard - and the pipeline becomes routine.
