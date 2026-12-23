# Remote Sensing Analysis

A satellite image is not a photograph - it is a stack of **measurements**.
Each pixel records how much light the ground reflected in several
wavelength bands, and the whole craft of remote sensing analysis is
turning those numbers into information: how green the vegetation is, where
the water and the burn scars are, what land cover each pixel belongs to,
and what changed since last month.

This course is **practical and concrete**. Every lesson explains one idea
directly, shows it as a real formula or a short GDAL/rasterio/NumPy
snippet, and draws the workflow as a diagram. After each lesson there is a
short quiz; at the end, a final quiz covers the whole course.

What you will build understanding for, in order:

1. **Spectral bands and band math** - what the numbers in a pixel mean
2. **Vegetation indices** - NDVI, SAVI, EVI
3. **Water and burn indices** - NDWI, NBR
4. **Image enhancement and composites** - making imagery readable
5. **Unsupervised classification** - k-means and ISODATA
6. **Supervised classification** - maximum likelihood and random forest
7. **Change detection** - measuring what moved between two dates
8. **Processing rasters** - doing it for real with GDAL and rasterio

The running examples use **Sentinel-2** (10-20 m, 13 bands) and
**Landsat 8/9** (30 m), the two workhorses of open optical imagery. Learn
the analysis here and it transfers to any multispectral sensor.
