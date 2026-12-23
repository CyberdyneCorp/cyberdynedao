# Radiometric and atmospheric correction

A raw image is not yet physically meaningful. Getting from raw counts to
comparable surface reflectance is a **correction chain**, and it runs in a
sensible order.

- **Radiometric correction** first fixes the sensor itself: it converts raw
  **digital numbers** to physical **radiance** using the sensor's
  calibration (gain and offset), and repairs artifacts like dropped lines,
  striping between detectors, and dark-current bias. This makes bands and
  scenes comparable in physical units.
- **Atmospheric correction** then removes what the air did (from the
  atmosphere lesson): the additive **path radiance** from scattering and the
  **transmission losses** from absorption. The goal is **surface
  reflectance** - what the ground would look like with no atmosphere - so
  images from different dates and angles can be compared and indices behave
  consistently.

The simplest atmospheric method is **Dark Object Subtraction (DOS)**: assume
the darkest pixels in a scene (deep shadow, clear water) should be near
zero, so whatever brightness they show is haze, and subtract it:

```python
import numpy as np

# Dark Object Subtraction - a first-order haze removal
def dark_object_subtract(band: np.ndarray) -> np.ndarray:
    haze = np.percentile(band, 1)     # ~ darkest real pixels = path radiance
    corrected = band - haze
    return np.clip(corrected, 0, None)  # no negative reflectance
```

DOS is a rough approximation. Physically based models (6S, MODTRAN, Sen2Cor
for Sentinel-2, LaSRC for Landsat) model scattering and absorption from
aerosol and water-vapor estimates and are what analysis-ready products use.
The order matters: **DN to radiance, then radiance to surface reflectance** -
never mix scenes from before and after correction.

```mermaid
graph LR
    DN["Raw digital numbers"] --> RAD["Radiometric correction to radiance"]
    RAD --> TOA["Top of atmosphere reflectance"]
    TOA --> ATM["Atmospheric correction"]
    ATM --> SR["Surface reflectance"]
    SR --> READY["Analysis ready and comparable"]
```

Remember: correct the sensor first (DN to radiance), then remove the
atmosphere (to surface reflectance); only then are indices and multi-date
comparisons trustworthy.
