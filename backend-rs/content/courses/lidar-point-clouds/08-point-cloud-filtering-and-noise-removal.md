# Point cloud filtering and noise removal

Raw clouds contain **outliers** - birds and dust high above the surface,
multipath returns below it, and scattered sensor noise. Before any
classification or modelling you clean the cloud, or every downstream step
inherits the errors.

Two workhorse statistical filters:

- **Statistical Outlier Removal (SOR)** - for each point, look at its *k*
  nearest neighbours and compute the mean distance to them. Points whose
  mean neighbour distance is far above the global average (more than a set
  number of standard deviations) are isolated, so they are dropped.
- **Radius Outlier Removal (ROR)** - drop any point that has fewer than a
  minimum number of neighbours within a fixed radius. Sparse, lonely
  points are noise.

The SOR test in one line:

```text
Keep a point if:  mean_dist(point) <= global_mean + (m * global_std)

k                = neighbours per point (e.g. 8)
m                = std-dev multiplier / threshold (e.g. 1.0)
global_mean/std  = statistics of all points' mean neighbour distances
Higher m keeps more points; lower m is more aggressive.
```

A PDAL pipeline that applies SOR and writes a cleaned LAZ:

```json
{
  "pipeline": [
    "dirty.laz",
    {
      "type": "filters.outlier",
      "method": "statistical",
      "mean_k": 8,
      "multiplier": 1.0
    },
    {
      "type": "filters.range",
      "limits": "Classification![7:7]"
    },
    "clean.laz"
  ]
}
```

PDAL's `filters.outlier` marks outliers as classification **7 (low point
noise)**; the `filters.range` step then keeps everything that is *not*
class 7. Other cleanups include **deduplication** (removing exact
duplicate points) and **voxel-grid downsampling** (one representative
point per small 3D cell) to thin dense data uniformly.

```mermaid
graph LR
    RAW["Raw noisy cloud"] --> KNN["Find k nearest neighbours"]
    KNN --> STAT["Mean neighbour distance"]
    STAT --> TEST["Compare to global mean plus m sigma"]
    TEST --> KEEP["Inlier keep"]
    TEST --> DROP["Outlier mark noise"]
    KEEP --> CLEAN["Clean cloud"]
```

Remember: clean first. Statistical and radius filters remove isolated
outliers by neighbourhood density; voxel downsampling thins uniformly
without discarding structure.
