# SAR and InSAR

Optical satellites need sunlight and a clear sky. **Radar** does not: it
carries its own illumination and its microwaves pass through clouds, so a
**Synthetic Aperture Radar (SAR)** sensor images the Earth day and night,
in any weather. Better still, by comparing the **phase** of two radar
passes - **interferometry (InSAR)** - we can measure ground movement to
the millimetre, mapping earthquakes, subsidence, volcanoes and
infrastructure motion from orbit.

This course is **advanced but concrete**: every lesson explains one idea
directly, grounds it in a real formula or a processing snippet (SNAP,
ISCE, GDAL, NumPy), and draws it as a diagram. A short quiz follows each
lesson; a final quiz covers the whole course.

What you will build understanding for, in order:

1. **Radar basics and the SAR principle** - why a synthetic aperture
2. **SAR geometry and image formation** - range, azimuth, slant vs ground
3. **Backscatter and polarimetry** - what the surface returns
4. **Speckle and multilooking** - the grainy noise and how to tame it
5. **Interferometry (InSAR)** - the phase and the interferogram
6. **Deformation and DEM generation** - turning phase into motion or height
7. **Time-series InSAR** - PS-InSAR and SBAS over many images
8. **Sentinel-1 and processing tools** - SNAP and ISCE in practice

Grounded throughout in real missions and standards: **Sentinel-1** (C-band,
Copernicus), TerraSAR-X, ALOS-2, the **SLC** product, WGS84 and UTM
geocoding, and the open toolchains that turn raw radar into maps of motion.
