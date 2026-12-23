# MLOps for geospatial: inference at scale and evaluation

A trained model is worthless until it runs reliably on real scenes and you
can trust its numbers. **Geospatial MLOps** is inference at scale plus
honest evaluation plus keeping the model healthy over time.

**Inference at scale.** Scenes are gigapixels, so you run the model in the
same tiles you trained on - but the seams show. Two techniques matter:

- **Overlapping tiles** - predict on patches that overlap, then blend, so
  objects split across a tile edge are not cut in half.
- **Georeferenced stitching** - write predictions back with each tile's
  transform and CRS so the mosaic is a valid map layer (a GeoTIFF or, for
  segmentation, vectorized polygons).

```python
with rasterio.open("out.tif", "w", **profile) as dst:
    for tile, window in tiled(scene, size=512, overlap=64):
        pred = model(preprocess(tile)).argmax(1)   # class per pixel
        dst.write(pred.numpy(), window=window)     # georeferenced write
```

**Honest evaluation.** Report the metric that matches the task and never
on data seen in training:

- Classification: precision, recall, F1 (accuracy alone hides imbalance).
- Segmentation: mean IoU per class.
- Detection: mean average precision (**mAP**) at an IoU threshold.
- Always keep a **spatially held-out** test region - a different scene or
  area - so the score reflects new geography, not memorized tiles.

**Keep it healthy.** Sensors, seasons and land use drift, so a model
degrades over time (**domain shift**). Monitor prediction distributions,
sample outputs for review, and plan to retrain - and record model version,
training data, and CRS assumptions for reproducibility.

```mermaid
graph LR
    SCENE["New scene gigapixels"] --> TILES["Overlapping tiles"]
    TILES --> INFER["Model inference"]
    INFER --> STITCH["Georeferenced stitch"]
    STITCH --> MAP["Map layer GeoTIFF or vectors"]
    MAP --> EVAL["Evaluate on held out region"]
    EVAL --> MON["Monitor drift and retrain"]
    MON --> INFER
```

Remember: predict on overlapping tiles and stitch back into a real map,
evaluate with task-appropriate metrics on spatially held-out data, and
monitor for drift so the model stays trustworthy in production.
