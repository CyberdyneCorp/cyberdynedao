# Precision agriculture and forest monitoring

Vegetation is where remote sensing pays off directly. Two applied domains
share the same toolkit but ask different questions: **precision
agriculture** manages a single field intensively over a season, while
**forest monitoring** watches large areas for slow growth and sudden loss.

**Precision agriculture** treats a field as spatially variable, not
uniform. NDVI (and its saturation-resistant cousins) maps crop vigour
within the field, revealing zones that need different treatment:

- **Management zones** - cluster the vigour map into a few zones and apply
  variable-rate fertiliser or irrigation per zone rather than a flat rate.
- **In-season monitoring** - a rising then plateauing NDVI curve tracks the
  crop's phenology; an unexpected dip flags stress, pest or water problems
  early.
- **Yield estimation** - integrated growing-season NDVI correlates with
  final yield.

Zonal statistics summarise a raster within each field polygon - the core
operation. With rasterstats over a GeoJSON of field boundaries:

```python
from rasterstats import zonal_stats

zs = zonal_stats("fields.geojson", "ndvi.tif",
                 stats=["mean", "min", "max", "std"])
# zs[0] -> {'mean': 0.71, 'min': 0.32, 'max': 0.88, 'std': 0.09}
# high std within a field => heterogeneous vigour => candidate for zoning
```

**Forest monitoring** works at landscape scale. The same indices, plus
radar, drive two products the world relies on:

- **Change / loss detection** - annual comparison flags deforestation;
  Global Forest Watch and the Hansen dataset map tree-cover loss yearly.
- **Biomass and structure** - **lidar** and, from space, **GEDI** and
  **NISAR** estimate canopy height and above-ground biomass, which optical
  indices alone cannot see because NDVI saturates over dense canopy.

Above-ground biomass is commonly related to canopy height through an
**allometric power law** fitted from field plots:

```text
AGB = a * H^b

AGB = above-ground biomass (Mg per hectare)
H   = canopy height from lidar or GEDI (metres)
a, b = coefficients fitted to field measurements
```

Modern practice adds machine learning: a **CNN or vision transformer**
performs **semantic segmentation** to label every pixel (crop type, forest
versus non-forest), and **geospatial foundation models** pretrained on
Sentinel and Landsat archives are fine-tuned for these tasks with far fewer
labels than training from scratch.

```mermaid
graph TD
    S2["Sentinel-2 time series"] --> IDX["Vegetation indices"]
    IDX --> ZONE["Field zonal statistics"]
    ZONE --> VRA["Variable rate management"]
    IDX --> LOSS["Forest loss detection"]
    LIDAR["Lidar and GEDI"] --> BIO["Canopy height and biomass"]
    LOSS --> ALERT["Deforestation alerts"]
```

Remember: the same vegetation indices serve precision farming (zonal, per
field, in season) and forest monitoring (change and biomass at landscape
scale), with lidar and ML filling in what optical indices cannot.
