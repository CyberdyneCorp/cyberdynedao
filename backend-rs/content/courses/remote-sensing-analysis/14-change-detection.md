# Change detection

**Change detection** compares imagery of the same place at two (or more)
dates to find what changed - deforestation, new construction, flooding,
burn scars, crop rotation. The output is either a change/no-change mask or
a map of change types.

The non-negotiable prerequisite is **alignment**. Both dates must share
the same **CRS**, grid and pixel positions (**co-registration**), and
ideally be **radiometrically comparable** (surface reflectance,
cloud-masked, similar sun angle) so that real surface change is not
drowned out by geometry or atmosphere.

Common techniques, from simple to structured:

- **Image differencing** - subtract one date's band or index from the
  other; large magnitude means change. On NDVI this flags vegetation loss
  or gain directly:

```python
import numpy as np
d_ndvi = ndvi_after - ndvi_before        # per-pixel change
# threshold at a couple of standard deviations to make a change mask
thr = 2 * np.nanstd(d_ndvi)
change = np.abs(d_ndvi) > thr
```

- **Index differencing for a purpose** - dNBR (burns), dNDWI (water
  extent), dNDVI (vegetation) target a specific process.
- **Post-classification comparison** - classify each date independently,
  then compare the class maps to get a **from-to** change matrix (forest
  -> bare, water -> vegetation). Interpretable, but errors in either map
  add up.
- **Change Vector Analysis (CVA)** - treat the multiband change as a
  vector per pixel; its **magnitude** says how much changed and its
  **direction** hints at the type of change.

Set the change **threshold** deliberately - too low flags noise, too high
misses real change; a few standard deviations of the difference is a
common starting point.

```mermaid
graph TD
    T1["Image date 1"] --> COREG["Co-register and mask clouds"]
    T2["Image date 2"] --> COREG
    COREG --> METHOD{"Change method"}
    METHOD -->|"magnitude"| DIFF["Index differencing dNDVI dNBR"]
    METHOD -->|"from to"| PCC["Post classification comparison"]
    METHOD -->|"multiband"| CVA["Change vector analysis"]
    DIFF --> THR["Threshold to change mask"]
    PCC --> MAT["From to change matrix"]
    CVA --> THR
```

Remember: co-register and radiometrically match first, then difference or
compare classifications; the threshold decides signal from noise.
