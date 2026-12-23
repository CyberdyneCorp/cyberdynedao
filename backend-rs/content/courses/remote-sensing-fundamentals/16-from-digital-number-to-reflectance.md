# From digital number to reflectance

This lesson makes the chain concrete with real numbers. A pixel arrives as
a **digital number (DN)** - an integer count with no physical meaning on its
own. The satellite provider ships **metadata** (Landsat's MTL file,
Sentinel-2's product XML) with the calibration coefficients that convert it.

For **Landsat 8**, going straight to **top-of-atmosphere (TOA) reflectance**
uses a simple linear rescale plus a solar-angle correction:

```python
import numpy as np

# Landsat 8 - DN to top-of-atmosphere reflectance
# rho' = M_rho * DN + A_rho   (coefficients from the MTL metadata)
M_rho = 2.0e-5     # REFLECTANCE_MULT_BAND_x
A_rho = -0.1       # REFLECTANCE_ADD_BAND_x

def dn_to_toa_reflectance(dn: np.ndarray, sun_elevation_deg: float) -> np.ndarray:
    rho_prime = M_rho * dn + A_rho              # uncorrected reflectance
    rho = rho_prime / np.sin(np.radians(sun_elevation_deg))  # solar angle
    return np.clip(rho, 0, 1)

# Example: DN = 12000, sun 55 deg above horizon
#   rho' = 2.0e-5 * 12000 - 0.1 = 0.14
#   rho  = 0.14 / sin(55 deg) = 0.14 / 0.819 = 0.171
```

Why divide by the sine of the **sun elevation**? When the Sun is low, the
same surface receives less illumination per unit area, so the raw value must
be scaled up to recover true reflectance. This normalization lets scenes
from different seasons and latitudes be compared.

TOA reflectance still includes the atmosphere. Applying the previous
lesson's atmospheric correction converts TOA to **surface reflectance** -
the analysis-ready value, typically stored 0 to 1 (or scaled to integers).
Only at this point should you compute indices like NDVI or run a classifier,
because the numbers now mean the same thing across bands, dates and places.

```mermaid
graph LR
    DN["Digital number integer"] --> SCALE["Apply gain and offset"]
    SCALE --> TOAP["Uncorrected reflectance"]
    TOAP --> SUN["Divide by sine of sun elevation"]
    SUN --> TOA["Top of atmosphere reflectance"]
    TOA --> ATMC["Atmospheric correction"]
    ATMC --> SR["Surface reflectance zero to one"]
```

Remember: DN is meaningless until you apply the metadata coefficients; a
gain-and-offset rescale plus a solar-angle term gives TOA reflectance, and
atmospheric correction finishes the job at surface reflectance - the value
every downstream analysis should use.
