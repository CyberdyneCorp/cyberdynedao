# Dense matching and point clouds

The sparse cloud from bundle adjustment has only tie points - thousands of
them, but far too few to model a surface. **Dense matching (Multi-View
Stereo, MVS)** now uses the *solved* camera poses to compute a depth for
**many pixels**, producing a **dense point cloud** with millions or
billions of coloured 3D points.

The key advantage: because the poses are already known from SfM, the
**epipolar geometry** is fixed. For any pixel in one image, its match in
another must lie on a single line (the **epipolar line**), turning a 2D
search into a cheap 1D search along that line.

```python
# Per-pixel depth from a known stereo pair (baseline B, focal f in pixels)
import numpy as np

def depth_from_disparity(disparity, focal_px, baseline_m):
    # disparity is a per-pixel array; 0 means no match found
    depth = np.full_like(disparity, np.nan, dtype=float)
    valid = disparity > 0
    depth[valid] = focal_px * baseline_m / disparity[valid]
    return depth        # Z per pixel; unproject with K to get X, Y, Z
```

Algorithms such as **Semi-Global Matching (SGM)** and PatchMatch-MVS
estimate a disparity/depth for every pixel, enforce smoothness so surfaces
are coherent, then **fuse** the depth maps from all overlapping images into
one consistent point cloud, rejecting points that only one view sees.

Quality depends on:

- **Image overlap** - typically **70-80% front and 60-70% side** so every
  ground point is seen from many angles.
- **Texture** - bland surfaces (smooth water, fresh snow) match poorly.
- **GSD** (Ground Sample Distance) - the ground size of one pixel, which
  sets the finest detail you can resolve:

```text
    GSD = (sensor_pixel_size * flying_height) / focal_length
    e.g. lower flight or longer lens -> smaller GSD -> finer detail
```

```mermaid
graph LR
    POSES["Known poses from SfM"] --> EPI["Epipolar one dimensional search"]
    EPI --> DEPTH["Per pixel depth maps"]
    DEPTH --> FUSE["Fuse across all views"]
    FUSE --> DENSE["Dense coloured point cloud"]
    DENSE --> FILTER["Reject inconsistent points"]
```

Remember: SfM finds where the cameras were; dense matching then exploits
those known poses and epipolar lines to compute depth for nearly every
pixel and fuse it into the point cloud that surfaces and orthos are built
from.
