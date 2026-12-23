# Speckle and multilooking

Look at any single-look SAR image and it appears **grainy**, salt-and-
pepper even over uniform fields. That is **speckle** - not sensor noise
but a real interference effect: each resolution cell holds many tiny
scatterers whose coherent returns add with random phases, so the summed
amplitude fluctuates from cell to cell.

Speckle is **multiplicative** (it scales with the signal) and, for
single-look intensity, follows an exponential distribution whose standard
deviation equals its mean - a signal-to-noise ratio of 1. It must be
reduced before you can read or classify the image.

**Multilooking** is the classic remedy: average `N` independent looks (in
frequency sub-bands or by averaging neighbouring pixels). Averaging
independent intensity samples cuts the relative noise:

```text
Speckle standard deviation after averaging N looks:
  sigma / mean  =  1 / sqrt(N)

Averaging 4 looks halves the relative speckle (1/sqrt(4) = 0.5)
but coarsens resolution by ~4x. It is a resolution-vs-noise trade.
```

A simple boxcar multilook in NumPy:

```python
import numpy as np

def multilook(intensity, looks=(1, 4)):
    az, rg = looks              # average 1 in azimuth, 4 in range
    a, r = intensity.shape
    a, r = a - a % az, r - r % rg
    block = intensity[:a, :r].reshape(a // az, az, r // rg, rg)
    return block.mean(axis=(1, 3))   # mean over each look window
```

Beyond boxcar averaging, **adaptive speckle filters** (Lee, Refined Lee,
Frost) smooth flat areas while preserving edges and points. Multilooking
also makes pixels roughly square on the ground, easing later geocoding.

```mermaid
graph LR
    SLC["Single look image"] --> SPK["Grainy speckle SNR one"]
    SPK --> ML["Multilook average N looks"]
    ML --> RED["Speckle down by root N"]
    ML --> COARSE["Resolution coarsened"]
    RED --> READ["Cleaner for classification"]
```

Remember: speckle is coherent interference, not random noise; average
independent looks to reduce it by 1/sqrt(N), trading away resolution.
