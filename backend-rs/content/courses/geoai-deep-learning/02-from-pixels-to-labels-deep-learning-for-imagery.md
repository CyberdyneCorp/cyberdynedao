# From pixels to labels: deep learning for imagery

A satellite image is a **tensor**: height by width by channels. A
Sentinel-2 tile might be `[13, 512, 512]` - 13 spectral bands, each a
512 by 512 grid of reflectance values. Classic remote sensing hand-crafts
features from these bands (for example the **NDVI** vegetation index):

```text
NDVI = (NIR - Red) / (NIR + Red)
```

That works, but a human has to design each feature. **Deep learning**
instead *learns* the features. A **convolutional neural network (CNN)**
slides small learnable filters across the image; early layers learn edges
and textures, deeper layers learn crops, roads, rooftops - all fitted from
labelled examples rather than written by hand.

Earth observation imagery differs from ordinary photos in ways that
matter:

- **More than 3 channels** - not just RGB. Red-edge, near-infrared and
  short-wave infrared carry vegetation, water and moisture signal, so a
  model input layer must accept `in_channels` beyond 3.
- **Physical scale** - every pixel covers a known ground distance (10 m
  for Sentinel-2 visible bands). Object size in pixels is meaningful.
- **Georeferenced** - each pixel maps to a coordinate through the raster's
  CRS and geotransform, so predictions become real map layers.

The task you choose defines the output shape:

```mermaid
graph LR
    IMG["Image tensor bands by H by W"] --> MODEL["Neural network"]
    MODEL --> CLS["Classification one label per tile"]
    MODEL --> SEG["Segmentation one label per pixel"]
    MODEL --> DET["Detection boxes with classes"]
    MODEL --> CHG["Change detection difference map"]
```

A minimal first layer that accepts all 13 Sentinel-2 bands:

```python
import torch.nn as nn

# a conv that reads 13 spectral bands, not just RGB
first = nn.Conv2d(in_channels=13, out_channels=64, kernel_size=3, padding=1)
```

Remember: deep learning replaces hand-designed indices with features
learned from labelled imagery - but the geospatial context (extra bands,
ground scale, georeferencing) stays essential.
