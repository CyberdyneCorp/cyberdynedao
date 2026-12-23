# Digital images: pixels, sampling & colour

A **digital image** is a 2-D grid of **pixels**, each holding a number (or a
small tuple of numbers). Producing one from the continuous world takes two steps:

- **Sampling** — chop the scene into a grid of locations. More samples → higher
  **spatial resolution** (sharper detail). Too few → blocky pixels and aliasing.
- **Quantisation** — round each sample's brightness to a fixed set of levels.
  8 bits gives $2^8 = 256$ grey levels; too few levels causes visible **banding**.

A greyscale pixel is one intensity $I \in [0, 255]$; a colour pixel is usually
three — **R, G, B**. But RGB mixes brightness and colour, so we often convert to
spaces that separate them: **YCbCr** (luma $Y$ + two chroma channels, used by
JPEG and video), **HSV** (hue/saturation/value), or device-independent **CIELAB**.

```mermaid
flowchart LR
  SCENE["Continuous scene"] --> LENS["Lens + sensor"]
  LENS --> SAMP["Sampling (grid)"]
  SAMP --> QUANT["Quantisation (bit depth)"]
  QUANT --> IMG["Digital image f(x,y)"]
  IMG --> COLOR["Colour-space convert (RGB to YCbCr)"]
```

The eye is far more sensitive to **luma** than to **chroma**, which is why almost
every codec keeps full-resolution $Y$ but **subsamples** the colour channels.

**Next:** reshaping brightness with intensity transforms.
