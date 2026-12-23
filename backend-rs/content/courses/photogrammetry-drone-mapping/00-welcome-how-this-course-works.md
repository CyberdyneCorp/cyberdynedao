# Photogrammetry and Drone Mapping

Photogrammetry is the science of **measuring the world from photographs**.
Point a camera at a scene from two or more positions and, if you know how
the camera behaves and where it was, you can recover the 3D coordinates of
everything it saw. Modern drones automate the capture; modern software
automates the maths. The result is survey-grade 3D: orthomosaics, digital
surface models, and terrain models.

The approach here is **direct and concrete**: every lesson explains one
idea, grounds it in a real formula or a short code snippet
(NumPy/OpenCV/GDAL), and draws it as a diagram. After each lesson there is
a short quiz; at the end, a final quiz covers the whole course.

What you will build understanding for, in order:

1. **Camera geometry** - the pinhole model and the projection matrix
2. **Interior and exterior orientation** - calibration and camera pose
3. **Stereoscopy** - the collinearity equations and depth from parallax
4. **Structure from motion** - and bundle adjustment
5. **Ground control points** - georeferencing to a real CRS
6. **Dense matching** - from sparse tie points to dense point clouds
7. **DSM and DTM** - surface versus bare-earth terrain models
8. **Orthomosaics and workflows** - Pix4D and OpenDroneMap end to end

The thread through all of it: a pixel is a **ray** in space. Photogrammetry
is the discipline of intersecting those rays precisely enough to trust the
numbers that fall out.
