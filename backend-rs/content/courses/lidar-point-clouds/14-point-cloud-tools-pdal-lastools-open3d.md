# Point cloud tools - PDAL, LAStools, Open3D

You rarely write point cloud algorithms from scratch. Three toolsets cover
most work; knowing which to reach for is half the job.

- **PDAL (Point Data Abstraction Library)** - the "GDAL of point clouds".
  You describe a **pipeline** as JSON: a reader, a chain of filters, and a
  writer. It reads and writes LAS/LAZ and many other formats, reprojects
  between CRSs, classifies ground, and rasterizes to GeoTIFF. Ideal for
  scripted, reproducible batch processing.
- **LAStools** - a fast suite of command-line programs (`lasground`,
  `lasclassify`, `las2dem`, `lasheight`, `lasclip`...). Extremely quick on
  huge airborne datasets; the industry workhorse for production terrain
  pipelines. (Some tools are open, others licensed.)
- **Open3D** - a Python/C++ library for **interactive and algorithmic** 3D
  work: visualization, registration (ICP), voxel downsampling, normal
  estimation, plane and cluster segmentation. Best for research,
  prototyping and TLS registration rather than georeferenced batch mapping.

A PDAL reproject-and-thin pipeline (CRS by EPSG code):

```json
{
  "pipeline": [
    "input.laz",
    { "type": "filters.reprojection", "out_srs": "EPSG:32631" },
    { "type": "filters.voxelcentroidnearestneighbor", "cell": 0.5 },
    "output_utm.laz"
  ]
}
```

The same downsample-and-plane-fit idea in Open3D Python:

```python
import open3d as o3d

pcd = o3d.io.read_point_cloud("scan.ply")
pcd = pcd.voxel_down_sample(voxel_size=0.5)      # thin uniformly

# fit the dominant plane (e.g. a wall or floor) with RANSAC
plane, inliers = pcd.segment_plane(
    distance_threshold=0.05, ransac_n=3, num_iterations=1000
)
a, b, c, d = plane                                # plane ax+by+cz+d=0
ground = pcd.select_by_index(inliers)
```

```mermaid
graph LR
    JOB["Point cloud job"] --> Q1{"Scripted batch mapping"}
    Q1 -->|"yes"| PDAL["PDAL pipelines and LAStools"]
    Q1 -->|"no"| Q2{"Interactive or research 3D"}
    Q2 -->|"yes"| O3D["Open3D"]
    Q2 -->|"no"| GIS["QGIS or ArcGIS viewers"]
```

Remember: PDAL for reproducible pipelines, LAStools for fast production
terrain, Open3D for interactive and algorithmic 3D. They interoperate
through LAS/LAZ.
