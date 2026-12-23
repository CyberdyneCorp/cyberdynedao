# Object storage and tiling services - MinIO, TiTiler

The bulk of a geospatial platform's bytes live in **object storage** -
imagery, archives, tiles. **MinIO** is a self-hosted, **S3-compatible**
object store: the same API and SDKs as Amazon S3, so code that talks to S3
works unchanged against MinIO on your own hardware. Buckets hold objects
addressed by key; clients read **byte ranges** over HTTP - exactly what
COG needs.

```python
# MinIO speaks the S3 API - boto3 works unchanged
import boto3

s3 = boto3.client("s3", endpoint_url="https://minio.internal:9000",
                  aws_access_key_id="KEY", aws_secret_access_key="SECRET")
s3.upload_file("s2_cog.tif", "scenes", "2024/06/s2_cog.tif")

# A range GET fetches only part of an object (how COG reads a tile)
head = s3.get_object(Bucket="scenes", Key="2024/06/s2_cog.tif",
                     Range="bytes=0-16383")   # just the header
```

Serving a raster as a slippy **map** means turning it into **tiles** -
small 256x256 images at fixed zoom levels in the **Web Mercator**
(EPSG:3857) tiling scheme, addressed as `z/x/y`. You can **pre-render**
tiles (fast, but huge storage and stale on update) or generate them
**dynamically**.

**TiTiler** is a FastAPI-based **dynamic tiler**: it reads a COG straight
from object storage and renders `z/x/y` tiles on request, applying
rescaling, colormaps, and band math (like NDVI) on the fly. Because COGs
have overviews and internal tiles, TiTiler only reads the few bytes each
output tile needs.

```text
# TiTiler renders a tile on demand from a COG in object storage
GET /cog/tiles/12/2200/1343.png?url=s3://scenes/2024/06/s2_cog.tif
    &rescale=0,3000&colormap_name=viridis

# z/x/y -> Web Mercator tile bounds -> COG overview + range reads -> PNG
```

Dynamic tiling means **no pre-rendering**: add a new scene to the bucket
and it is instantly viewable, at the cost of compute per tile (mitigated
by a CDN or tile cache in front).

```mermaid
graph LR
    COG["COG in MinIO object storage"] --> TITILER["TiTiler dynamic tiler"]
    REQ["Map requests z x y tile"] --> TITILER
    TITILER --> RANGE["Range reads only needed COG bytes"]
    RANGE --> RENDER["Rescale colormap band math"]
    RENDER --> PNG["PNG tile to the map"]
    PNG --> CACHE["CDN or tile cache"]
```

Remember: MinIO gives you S3-compatible object storage on your own
hardware, and TiTiler turns COGs into map tiles on demand - no giant
pre-rendered tile pyramid to build and keep fresh.
