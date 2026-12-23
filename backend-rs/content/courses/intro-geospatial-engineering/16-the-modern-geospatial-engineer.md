# The modern geospatial engineer

The field has shifted from desktop maps to a **cloud-native, AI-driven**
discipline. The modern geospatial engineer combines classic GIS knowledge
with data engineering and machine learning.

Three forces defining the modern practice:

**1. GeoAI - machine learning on spatial data.** Deep learning now does at
scale what once needed manual interpretation:

- **Semantic segmentation** - label every pixel (building, road, water,
  crop) using convolutional neural networks (CNNs) and, increasingly,
  **vision transformers**.
- **Object detection** - find and count cars, ships, or solar panels in
  imagery.
- **Change detection** - compare imagery over time to spot new
  construction, deforestation, or flood extent.
- **Geospatial foundation models** - large models (such as Prithvi and
  Clay) pre-trained on huge satellite archives, then fine-tuned for a task
  with far less labeled data.

**2. Cloud and scale.** Data is too big to download. Platforms like
**Google Earth Engine** and the **Microsoft Planetary Computer** bring the
compute to the data, with STAC catalogs and COGs making planetary-scale
analysis routine. **MLOps** practices keep satellite model pipelines
reproducible and monitored.

**3. Digital twins.** Living 3D models of cities, factories, and
infrastructure - built on standards like **3D Tiles** and streamed with
**Cesium** - fuse live sensor data with geospatial models for simulation
and planning.

A minimal, modern GeoAI-flavored snippet - open imagery and run an
inference model per tile:

```python
import rasterio
import numpy as np

with rasterio.open("scene_cog.tif") as src:
    red = src.read(3).astype("float32")
    nir = src.read(4).astype("float32")

ndvi = (nir - red) / (nir + red + 1e-6)   # per-pixel index
mask = model.predict(ndvi)                # a trained segmentation model
```

```mermaid
graph TD
    ENG["Modern geospatial engineer"] --> AI["GeoAI segmentation and change detection"]
    ENG --> CLOUD["Cloud scale Earth Engine and STAC"]
    ENG --> TWIN["Digital twins 3D Tiles and Cesium"]
    AI --> FM["Geospatial foundation models"]
    CLOUD --> MLOPS["MLOps for satellite pipelines"]
    TWIN --> DECISION["Simulation and planning"]
```

Remember: the modern engineer still needs the fundamentals - coordinates,
data models, standards - but applies them with machine learning, cloud
compute, and 3D digital twins to answer questions at a scale that was
impossible a decade ago.
