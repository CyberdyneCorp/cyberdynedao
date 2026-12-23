# Preparing geospatial training data (tiles, labels, augmentation)

Models are only as good as their data, and geospatial data needs care
before it can train anything. A full Sentinel-2 scene is far too large for
a GPU, so you **tile** it into fixed patches (say 256 by 256) with a
little overlap, keeping each tile's geotransform so predictions can be
stitched back into a georeferenced map.

The labels must line up with the pixels. For **segmentation** you
rasterize vector polygons (land-cover classes) onto the same grid as the
imagery, in the same CRS:

```python
import rasterio
from rasterio.features import rasterize

with rasterio.open("scene.tif") as src:
    # burn class polygons onto the image grid to make a label mask
    mask = rasterize(
        ((geom, class_id) for geom, class_id in shapes),
        out_shape=(src.height, src.width),
        transform=src.transform,   # SAME grid as the imagery
    )
```

Three rules keep the dataset honest:

- **Normalize per band** - reflectance ranges differ across bands.
  Subtract each band's mean and divide by its standard deviation so no
  band dominates: `x = (x - mean) / std`.
- **Split by geography, not at random** - random tile splits leak, because
  neighbouring tiles are nearly identical. Split by **region or scene** so
  the validation area is genuinely unseen.
- **Handle class imbalance** - rare classes (landslides, solar farms) need
  weighting or oversampling, or the model just predicts "background".

**Augmentation** multiplies your labelled data by transforming tiles.
Geometric flips and 90-degree rotations are safe because imagery is
roughly rotation-invariant from above; be careful with colour jitter so
you do not destroy the physical meaning of the bands.

```mermaid
graph TD
    SCENE["Full georeferenced scene"] --> TILE["Tile into fixed patches"]
    VECTOR["Label polygons in same CRS"] --> RAST["Rasterize to mask"]
    TILE --> NORM["Normalize per band"]
    RAST --> NORM
    NORM --> SPLIT["Split by region not random"]
    SPLIT --> AUG["Augment flips and rotations"]
    AUG --> READY["Training ready dataset"]
```

Remember: align labels to the imagery grid and CRS, normalize per band,
split by geography to avoid leakage, and augment with transforms that
respect the physics of the bands.
