# Computer vision for satellite change detection

Free, frequent satellite imagery - **Landsat** (since the 1970s) and the
EU **Sentinel** program - turned Earth observation into a data science
problem. **Computer vision** lets us detect and map change across whole
regions automatically: deforestation, flood extent, algal blooms, urban
sprawl, burn scars. What once took a field team now runs on an image.

The key insight is that different surfaces reflect light differently across
**spectral bands**, and simple **band-math indices** already reveal a lot
before any deep learning:

```text
NDVI - Normalized Difference Vegetation Index (vegetation health):

    NDVI = (NIR - RED) / (NIR + RED)

    ~ 0.6 to 0.9  dense healthy vegetation
    ~ 0.2 to 0.5  sparse vegetation or shrub
    < 0.1         bare soil, rock, water, built-up

NDWI - Normalized Difference Water Index (open water, floods):

    NDWI = (GREEN - NIR) / (GREEN + NIR)      (positive over water)
```

**Change detection** compares two dates. The simplest method differences an
index: a stretch of forest whose NDVI drops from 0.8 to 0.2 between two
images is very likely **deforestation**; a rise in NDWI over dry land maps
a **flood**. Deep models (a **U-Net** semantic-segmentation network) go
further, labeling every pixel as forest, water, cloud or bare ground - and
learning subtler change than a single index.

A band-math change detector in a few lines:

```python
import numpy as np

def ndvi(nir, red):
    return (nir - red) / (nir + red + 1e-9)     # epsilon avoids divide by zero

ndvi_before = ndvi(img_2020["nir"], img_2020["red"])
ndvi_after  = ndvi(img_2024["nir"], img_2024["red"])

loss = (ndvi_before > 0.6) & (ndvi_after < 0.3)   # was forest, now bare
print("deforested pixels:", int(loss.sum()))
area_ha = loss.sum() * (10 * 10) / 10_000          # Sentinel-2 is 10 m pixels
```

Two practical cautions define real work here. **Clouds** masquerade as
change and must be masked out (or use cloud-penetrating **radar**, Sentinel-1
SAR, for floods). And **registration** matters: the two images must line up
pixel-for-pixel, or you detect motion that is not there. This work
underpins operational systems like Brazil's **PRODES and DETER** Amazon
monitoring and global flood-response mapping.

```mermaid
graph LR
    T1["Image time one"] --> IDX1["Compute index"]
    T2["Image time two"] --> IDX2["Compute index"]
    IDX1 --> DIFF["Difference the indices"]
    IDX2 --> DIFF
    CLOUD["Cloud mask"] --> DIFF
    DIFF --> MAP["Change map"]
    MAP --> AREA["Quantify area changed"]
```

Remember: spectral band math already detects a lot, deep segmentation
detects more, and clouds plus misregistration are the errors that will fool
you if you skip them.
