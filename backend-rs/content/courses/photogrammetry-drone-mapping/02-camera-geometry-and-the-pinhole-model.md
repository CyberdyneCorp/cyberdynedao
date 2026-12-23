# Camera geometry and the pinhole model

Every photogrammetric measurement starts with a model of how a 3D point
becomes a 2D pixel. The simplest faithful model is the **pinhole camera**:
light from a scene point passes through a single point (the **projective
centre**) and lands on the image plane. A point far from the camera
projects smaller; the governing constant is the **focal length** f.

For a point at camera-frame coordinates (X, Y, Z), the ideal perspective
projection onto the image plane is:

```text
x = f * X / Z
y = f * Y / Z
```

Divide by depth Z - that division is what makes projection **non-linear**
and is why distant objects shrink. To make the algebra linear we use
**homogeneous coordinates** and stack the parameters into a 3x3 **intrinsic
matrix** K, which maps a camera-frame ray to pixel coordinates:

```text
        [ fx   s   cx ]
    K = [  0  fy   cy ]
        [  0   0    1 ]

    s * [u v 1]^T = K * [X Y Z]^T   (point already in the camera frame)
```

Here **fx, fy** are focal length in pixels, **cx, cy** are the **principal
point** (where the optical axis meets the sensor, near the image centre),
and **s** is skew (almost always 0). Combined with the camera's position
and rotation in the world, the full mapping is the 3x4 **projection
matrix** P = K [R | t].

```mermaid
graph LR
    WORLD["World point X Y Z"] --> POSE["Rotation and translation R t"]
    POSE --> CAM["Camera frame coordinates"]
    CAM --> DIV["Divide by depth Z"]
    DIV --> K["Intrinsics K applies fx fy cx cy"]
    K --> PIX["Pixel u v"]
```

Remember: the pinhole model turns a 3D point into a pixel by a rotation, a
translation, a perspective division, and an intrinsic scaling. Every later
step either estimates these parameters or inverts this mapping.
