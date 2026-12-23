# Feature detection: corners, blobs & SIFT

To match, stitch or track images we need **features** — distinctive points that are
easy to find again under translation, rotation, scale and lighting changes.

- **Corners** — points where intensity changes in **two** directions (unlike an
  edge, which changes in one). The **Harris detector** examines the local
  structure tensor: if both of its eigenvalues are large, you have a corner; one
  large = edge; both small = flat. Corners are well-localised and repeatable.
- **Blobs** — compact regions that differ from their surroundings, found with the
  **Laplacian-of-Gaussian** (or its fast difference-of-Gaussians approximation)
  across multiple scales; the peak response also reveals the blob's **size**.
- **SIFT** — Scale-Invariant Feature Transform: detect blobs across a scale-space
  pyramid, assign each a dominant orientation, then describe its neighbourhood with
  a histogram of gradient orientations. The result is a **descriptor** that's robust
  to scale, rotation and modest lighting/viewpoint change, so the same point matches
  across very different photos. SURF, ORB and BRIEF are faster cousins.

These hand-crafted descriptors underpin **panorama stitching, structure-from-motion,
object recognition and visual SLAM** — and they motivate the learned features of
modern CNNs (covered in the Advanced track).

**Next:** moving and resampling pixels — geometric transforms.
