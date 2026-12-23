# Stereoscopy and the collinearity equations

**Stereoscopy** recovers depth the way your two eyes do: the same point
seen from two positions shifts across the image by an amount called
**parallax**, and that shift encodes distance. Near objects shift a lot;
far objects shift little.

For a simple **normal-case stereo pair** (two cameras a baseline **B**
apart, focal length **f**, and a horizontal pixel disparity **d** for a
matched point), depth is a clean inverse relationship:

```text
    Z = f * B / d        depth from disparity
    (small disparity -> far away;  large disparity -> close)
```

The rigorous, general statement of the geometry is the **collinearity
condition**: the object point, the projective centre, and the image point
all lie on **one straight line** (the ray). Written per image with the
rotation matrix elements r11..r33 and projective centre (Xo, Yo, Zo):

```text
    x = -f * ( r11(X-Xo) + r21(Y-Yo) + r31(Z-Zo) )
             / ( r13(X-Xo) + r23(Y-Yo) + r33(Z-Zo) )

    y = -f * ( r12(X-Xo) + r22(Y-Yo) + r32(Z-Zo) )
             / ( r13(X-Xo) + r23(Y-Yo) + r33(Z-Zo) )
```

These two equations per image point are the core of analytical
photogrammetry. Write them for the **same** object point in two overlapping
images and you get four equations in three unknowns (X, Y, Z) - solve them
and the two rays **intersect** at the 3D point. That intersection is
**space intersection** (triangulation). The reverse - solving for the
camera pose from known ground points - is **space resection**.

```mermaid
graph LR
    OBJ["Object point X Y Z"] --> RAY1["Ray to camera one"]
    OBJ --> RAY2["Ray to camera two"]
    RAY1 --> IMG1["Image point in photo one"]
    RAY2 --> IMG2["Image point in photo two"]
    IMG1 --> INT["Collinearity intersects rays"]
    IMG2 --> INT
    INT --> POS["Recovered 3D position"]
```

Remember: disparity gives quick depth for a rectified pair, but the
collinearity equations are the exact, rotation-aware statement that a
pixel, the lens centre, and the world point are collinear - the backbone
of everything that follows.
