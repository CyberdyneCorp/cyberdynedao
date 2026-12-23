# Backscatter and polarimetry

The brightness of a SAR pixel is its **backscatter** - the fraction of
transmitted power the surface scatters back to the antenna. It is reported
as a calibrated coefficient, usually **sigma nought** (per unit ground
area), in **decibels**:

```text
sigma0_dB = 10 * log10(sigma0_linear)

Typical C-band values:
  calm water            ~ -20 dB   (specular, dark)
  bare smooth soil      ~ -12 dB
  rough soil / crops    ~ -8 dB
  urban / double bounce ~  0 dB    (very bright)
```

Backscatter depends on **surface roughness** (relative to wavelength),
**geometry** (incidence angle) and **dielectric properties** (moisture -
wet soil returns more). Three scattering mechanisms dominate:

- **Surface (rough) scattering** - fields, bare ground.
- **Volume scattering** - forest canopies, dry snow (many small scatterers).
- **Double-bounce** - ground-then-wall corners, very bright in cities.

**Polarimetry** exploits the wave's **polarization**. The radar can
transmit and receive Horizontally (H) or Vertically (V), giving channels
**VV, VH, HH, HV**. The cross-pol channels (VH, HV) are sensitive to
volume scattering, so combining channels separates surface types - a
**dual-pol** Sentinel-1 VV+VH pair already distinguishes water, crops and
urban areas well. A **fully polarimetric** system measures all four to
form a scattering matrix and decompose the mechanisms.

```mermaid
graph TD
    PULSE["Polarized pulse"] --> SURF["Surface scattering fields"]
    PULSE --> VOL["Volume scattering canopy"]
    PULSE --> DB["Double bounce urban"]
    SURF --> POL["VV VH HH HV channels"]
    VOL --> POL
    DB --> POL
    POL --> CLASS["Classify surface types"]
```

Remember: backscatter (in dB) encodes roughness, geometry and moisture;
polarization channels add a second dimension that tells scattering
mechanisms apart.
