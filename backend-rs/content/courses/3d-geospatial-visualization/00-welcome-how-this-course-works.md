# 3D Geospatial Visualization

A flat map is a compromise: the Earth is a curved, three-dimensional body,
and every 2D projection distorts something to force it onto a plane. **3D
geospatial visualization** drops that compromise and renders the planet as
it is - a globe you can orbit, tilt, and fly across, draped in real terrain,
imagery, buildings, and streamed sensor data.

This course explains how that works, from first principles to a running
scene. The approach is **small and concrete**: every lesson explains one
idea directly, shows it in a short real example (a CesiumJS snippet, a glTF
or 3D Tiles JSON fragment, an ECEF coordinate calculation), and draws the
idea as a diagram. After each lesson there is a short quiz; at the end, a
final quiz covers the whole course.

What you will build understanding for, in order:

1. **From 2D maps to 3D globes** - why a globe, and what changes
2. **The Cesium digital globe** - the open engine for a virtual Earth
3. **Terrain and imagery in 3D** - elevation and pictures draped on the globe
4. **The glTF 3D model format** - the "JPEG of 3D" for individual models
5. **3D Tiles for massive datasets** - streaming cities and point clouds
6. **The real-time graphics pipeline** - GPU, shaders, and how a frame is drawn
7. **Camera, coordinates and ECEF** - the geodesy behind a virtual globe
8. **Building a 3D geospatial scene** - putting every piece together

By the end you will know how a digital globe is assembled, why 3D Tiles and
glTF are the standards for streaming 3D geospatial content, and how the GPU
turns coordinates into the pixels you see.
