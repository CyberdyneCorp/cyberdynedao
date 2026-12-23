# Geometric transforms & interpolation

**Geometric transforms** move pixels to new locations: translate, rotate, scale,
shear (together the **affine** family) or the more general **projective**
(homography) used for perspective correction. In homogeneous coordinates an affine
map is a single matrix multiply:

$$\begin{bmatrix} x' \\ y' \\ 1 \end{bmatrix} =
\begin{bmatrix} a & b & t_x \\ c & d & t_y \\ 0 & 0 & 1 \end{bmatrix}
\begin{bmatrix} x \\ y \\ 1 \end{bmatrix}.$$

The catch: output pixel centres rarely map back to exact input pixel centres, so we
must **interpolate**. We use **inverse mapping** (for each output pixel, find where
it came from) to avoid holes, then interpolate the value:

- **Nearest-neighbour** — copy the closest pixel. Fast, but blocky/jagged.
- **Bilinear** — weighted average of the 4 surrounding pixels. Smooth, cheap.
- **Bicubic / Lanczos** — use 16+ neighbours for sharper, higher-quality resampling.

Downscaling needs **pre-filtering** (blur first) to avoid aliasing; upscaling trades
smoothness against ringing. These resampling rules are exactly the ones video codecs
use for **sub-pixel motion compensation** in the Advanced track.

**Next:** test what you've learned.
