# Image enhancement and band composites

Indices reduce bands to a number; **composites** put three bands into the
red, green and blue channels of a display so a human can see the scene.
Which bands you assign changes what pops out.

- **True color** - Red, Green, Blue in R,G,B. Looks natural.
  Sentinel-2: B4, B3, B2.
- **False color (NIR)** - NIR, Red, Green in R,G,B. Vegetation glows
  bright red because it reflects so much NIR. Sentinel-2: B8, B4, B3.
- **SWIR composite** - SWIR, NIR, Red. Good for burn scars, geology and
  moisture. Sentinel-2: B12, B8, B4.

Raw reflectance usually looks dark and flat because real values crowd
into a narrow range. **Contrast enhancement** stretches that range to fill
the display. A simple **percentile (min-max) stretch** maps the 2nd and
98th percentiles to 0 and 255, clipping outliers:

```python
import numpy as np
def stretch(band, low=2, high=98):
    lo, hi = np.percentile(band, (low, high))
    out = (band - lo) / (hi - lo)          # scale the middle 96 percent
    return np.clip(out, 0, 1)              # clip the tails

rgb = np.dstack([stretch(red), stretch(green), stretch(blue)])
```

Other common enhancements: **histogram equalization** (spreads values so
every brightness level is about equally common) and **pan-sharpening**
(fuses a high-resolution panchromatic band with lower-resolution color
bands to sharpen the picture - Landsat B8 is 15 m, its color bands 30 m).

```mermaid
graph LR
    BANDS["Reflectance bands"] --> PICK["Assign three bands to R G B"]
    PICK --> TC["True color B4 B3 B2"]
    PICK --> FC["False color B8 B4 B3"]
    PICK --> SW["SWIR B12 B8 B4"]
    TC --> STR["Contrast stretch"]
    FC --> STR
    SW --> STR
    STR --> DISP["Readable display image"]
```

Remember: a composite is a choice of which physics to show in which color;
enhancement (stretching, equalization, pan-sharpening) then makes that
choice visible.
