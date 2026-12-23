# Structure from motion and bundle adjustment

Classical photogrammetry needed known camera poses to start. **Structure
from Motion (SfM)** removes that requirement: from an unordered set of
overlapping photos it solves for **both** the 3D structure of the scene
**and** the motion (pose) of the camera, simultaneously - which is exactly
what a drone survey needs.

The pipeline:

1. **Feature detection** - find distinctive keypoints in each image
   (SIFT, AKAZE) that survive scale and rotation changes.
2. **Feature matching** - match keypoints between overlapping images; a
   real-world point matched across many images is a **tie point**.
3. **Incremental reconstruction** - start from a good image pair, estimate
   its relative pose, triangulate points, then add images one by one,
   resecting each new camera and triangulating new points.
4. **Bundle adjustment** - the refinement that makes it accurate.

**Bundle adjustment (BA)** jointly optimises every camera's IO and EO and
every 3D point's coordinates at once, by minimising **reprojection error**:
the pixel distance between where each 3D point *lands* when projected and
where it was actually *observed*.

```python
# Reprojection error minimised by bundle adjustment (least squares)
# P_i = K_i [R_i | t_i]  projects world point X_j into image i
def reprojection_error(P, cameras, points, observations):
    total = 0.0
    for (i, j, u_obs, v_obs) in observations:  # point j seen in image i
        u, v = project(cameras[i], points[j])  # collinearity forward model
        total += (u - u_obs) ** 2 + (v - v_obs) ** 2
    return total  # BA adjusts cameras + points to minimise this sum
```

The name comes from the **bundles** of light rays from each camera that are
adjusted together until the rays best intersect. The output is a **sparse
point cloud** (the tie points) plus refined camera poses and calibration -
the geometric skeleton everything else hangs on.

```mermaid
graph LR
    IMGS["Overlapping images"] --> FEAT["Detect features"]
    FEAT --> MATCH["Match to tie points"]
    MATCH --> INCR["Incremental pose and structure"]
    INCR --> BA["Bundle adjustment"]
    BA --> SPARSE["Sparse cloud and refined poses"]
```

Remember: SfM finds structure and camera motion together from plain photos;
bundle adjustment is the least-squares heart that minimises reprojection
error so the whole block is internally consistent.
