# Sensor calibration and validation

Raw sensor counts are just numbers until you know what they mean. Turning
detector output into a trustworthy physical measurement is the job of
**calibration**; confirming it against independent truth is
**validation** (together, **cal/val**).

- **Radiometric calibration** - converts raw **digital numbers (DN)** into
  physical **radiance**, then often into **reflectance**. It corrects for
  each detector's gain and offset, and tracks how the sensor **degrades**
  over its lifetime. On-board references (solar diffusers, calibration
  lamps, deep-space views) provide known signals to check against.
- **Geometric calibration** - ensures every pixel is placed at the right
  location: correcting for the sensor's internal geometry, the pointing,
  and terrain, so the image **georeferences** correctly. Ground control
  points and a terrain model refine this.
- **Spectral calibration** - confirms each band actually measures the
  wavelength range it claims.

The basic radiometric conversion applies a per-band gain and offset:

```python
# DN -> at-sensor spectral radiance, then top-of-atmosphere reflectance
import numpy as np

def dn_to_radiance(dn, gain, offset):
    # gain and offset from the sensor's calibration file
    return gain * dn + offset

def radiance_to_toa_reflectance(radiance, esun, sun_elev_deg, earth_sun_au):
    theta_z = np.radians(90.0 - sun_elev_deg)      # solar zenith angle
    d = earth_sun_au                                # Earth-Sun distance (AU)
    return (np.pi * radiance * d**2) / (esun * np.cos(theta_z))

# Example: one band
rad = dn_to_radiance(dn=1820, gain=0.0135, offset=-0.21)   # W/m2/sr/um
ref = radiance_to_toa_reflectance(rad, esun=1560.0,
                                  sun_elev_deg=52.0, earth_sun_au=1.004)
```

**Validation** closes the loop: compare the calibrated product against
**in-situ** measurements - field spectrometers, buoys, reference targets
(deserts, dry lakebeds), or another well-characterized sensor
(cross-calibration). Cal/val is continuous over a mission's life, because
detectors drift; without it, a "reflectance" value cannot be compared
across sensors or over time.

```mermaid
graph TD
    DN["Raw digital numbers"] --> RAD["Radiometric to radiance"]
    RAD --> REF["To reflectance"]
    DN --> GEO["Geometric to correct location"]
    REF --> PROD["Calibrated product"]
    GEO --> PROD
    PROD --> VAL["Validate against in situ truth"]
    VAL --> DRIFT["Track detector drift over time"]
    DRIFT --> RAD
```

Remember: calibration turns counts into physical, comparable numbers and
places each pixel correctly; validation proves those numbers against
independent truth - and both must run for the life of the mission.
