# Distributed processing of imagery - Dask, Spark

A single scene fits in memory; a **year of continental imagery** does not.
Distributed frameworks split the work across many workers and read
directly from object storage, so you **scale the compute to the data**.

**Dask** parallelizes Python and integrates natively with the geo stack.
Libraries like **xarray**, **rioxarray**, and **dask-geopandas** hand Dask
a **lazy graph** of chunked operations; nothing runs until you call
`.compute()`, and then it runs across all cores or a cluster.

```python
# Compute NDVI over a large stack lazily, then run it distributed
import stackstac, xarray as xr
from dask.distributed import Client

client = Client(n_workers=8)               # local or cluster scheduler
stack = stackstac.stack(stac_items, assets=["red", "nir"],
                        chunksize=2048)     # a lazy Dask-backed DataArray

nir, red = stack.sel(band="nir"), stack.sel(band="red")
ndvi = (nir - red) / (nir + red)           # still lazy - just a graph
result = ndvi.median(dim="time").compute() # executes across workers
```

The core idea is a **task graph**: each chunk (a tile of a scene) is a
node, operations are edges, and the scheduler runs independent chunks in
parallel, moving as little data as possible. Because chunks map to COG
internal tiles, a worker reads only the bytes for its chunk.

**Apache Spark** takes the same split-and-parallelize idea to very large
**tabular and vector** workloads on a JVM cluster. **Apache Sedona**
(formerly GeoSpark) adds spatial types, spatial joins, and spatial
partitioning to Spark - the tool of choice for joining billions of points
against polygons.

Rule of thumb: **Dask** for array and raster science in the Python
ecosystem; **Spark plus Sedona** for massive vector and tabular spatial
joins.

```mermaid
graph TD
    DATA["Many scenes in object storage"] --> CHUNK["Split into chunks per tile"]
    CHUNK --> GRAPH["Lazy task graph"]
    GRAPH --> SCHED["Scheduler assigns chunks"]
    SCHED --> W1["Worker reads its chunk bytes"]
    SCHED --> W2["Worker reads its chunk bytes"]
    W1 --> AGG["Combine partial results"]
    W2 --> AGG
    AGG --> OUT["Final output back to storage"]
```

Remember: build a lazy graph of chunked operations, let a scheduler run
the chunks in parallel next to the data, and pick Dask for arrays or
Spark plus Sedona for huge vector joins.
