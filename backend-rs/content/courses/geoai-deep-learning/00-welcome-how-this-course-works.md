# GeoAI: Deep Learning for Geospatial

Earth observation now produces more imagery than humans can ever look at:
Sentinel-2 alone images the whole planet every few days at 10 m
resolution. **GeoAI** is the practice of turning that flood of pixels into
maps, counts, and change alerts using deep learning. This course connects
what you know about remote sensing (bands, projections, GeoTIFFs) with
modern neural networks (CNNs and transformers).

The approach is **concrete**: every lesson explains one idea directly,
shows it in a short **PyTorch** snippet or a formula, and draws the
pipeline as a diagram. After each lesson there is a short quiz; at the
end, a final quiz covers the whole course.

What you will build understanding for, in order:

1. **From pixels to labels** - why deep learning suits imagery
2. **Preparing training data** - tiles, labels, and augmentation
3. **CNNs for scene classification** - one label per image
4. **Semantic segmentation** - a label for every pixel (U-Net)
5. **Object detection** - boxes around ships, planes, buildings
6. **Change detection** - what is different between two dates
7. **Vision transformers and foundation models** - SatMAE, Prithvi
8. **MLOps for geospatial** - inference at scale and honest evaluation

This is the map. You should already be comfortable with raster data,
coordinate reference systems (EPSG:4326 vs a projected UTM CRS), and the
Sentinel and Landsat missions - this course adds the learning on top.
