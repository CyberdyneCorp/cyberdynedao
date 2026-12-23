# Containerized deployment, CI/CD and monitoring

A geospatial platform is many services - FastAPI, TiTiler, a STAC API,
PostGIS, MinIO, workers. **Containers** package each with its native
dependencies (GDAL, PROJ, GEOS), which are notoriously painful to install
by hand, so every environment runs the exact same stack.

```dockerfile
# Dockerfile - a geospatial API image with GDAL preinstalled
FROM ghcr.io/osgeo/gdal:ubuntu-small-3.9.0   # GDAL, PROJ, GEOS ready
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt   # fastapi, rasterio
COPY . .
EXPOSE 8000
CMD ["uvicorn", "app.main:app", "--host", "0.0.0.0", "--port", "8000"]
```

**CI/CD** builds and ships these images automatically: on every push, run
tests, build the image, and deploy. Spatial platforms add data-aware
steps - validate STAC items against the spec, check that outputs are valid
COGs.

```yaml
# .github/workflows/deploy.yml
on: { push: { branches: [main] } }
jobs:
  build-and-deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: pytest                              # unit and spatial tests
      - run: stac-validator catalog.json         # validate STAC
      - run: rio cogeo validate out.tif          # confirm valid COG
      - run: docker build -t registry/geo-api:${{ github.sha }} .
      - run: docker push registry/geo-api:${{ github.sha }}
```

An orchestrator (Kubernetes, or Compose for smaller setups) runs the
images, scales the stateless tilers and workers under load, and keeps them
healthy.

**Monitoring** matters doubly here because geospatial workloads are
heavy - a single tile request can trigger many range reads. Track the
signals that reveal spatial-specific pain:

- **Latency** - especially tile p95/p99; slow tiles ruin the map.
- **Throughput and errors** - requests per second, error rate per service.
- **Object-storage reads** - GET count and bytes per tile (a spike means a
  COG lost its overviews or internal tiling).
- **Database** - slow spatial queries, whether GiST indexes are used.
- **Cache hit rate** - the tile cache / CDN effectiveness.

**Prometheus** scrapes metrics, **Grafana** dashboards and alerts on them;
**structured logs** and **traces** (OpenTelemetry) show where a slow tile
spent its time.

```mermaid
graph LR
    PUSH["Push to main"] --> CI["CI test validate STAC and COG"]
    CI --> IMG["Build and push image"]
    IMG --> ORCH["Orchestrator runs and scales services"]
    ORCH --> METRICS["Prometheus metrics"]
    METRICS --> GRAF["Grafana dashboards and alerts"]
    ORCH --> TRACE["Traces locate slow tiles"]
```

Remember: containerize services with their GDAL/PROJ/GEOS stack, let CI/CD
validate STAC and COG outputs before shipping, and monitor tile latency
and object-storage reads - the signals unique to a geospatial platform.
