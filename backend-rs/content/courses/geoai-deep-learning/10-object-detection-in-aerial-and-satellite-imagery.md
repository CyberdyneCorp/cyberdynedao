# Object detection in aerial and satellite imagery

**Object detection** finds and **localizes discrete things** - each ship,
aircraft, storage tank, or vehicle gets a **bounding box** plus a class
and a confidence. It answers "where are the objects and how many?", which
segmentation (regions) and classification (one label) do not.

Overhead detection has its own character:

- **Objects are small** - a car may be 10 by 20 pixels; a model must keep
  fine spatial detail, so input tiles are often larger and higher
  resolution.
- **Any orientation** - a ship can point any way. Standard axis-aligned
  boxes fit loosely, so aerial work often uses **oriented (rotated)
  bounding boxes**.
- **Dense and clustered** - parking lots, container yards - many objects
  packed together stress the box-suppression step.

Modern detectors (the **YOLO** family, Faster R-CNN, DETR) predict many
candidate boxes, then remove duplicates with **non-maximum suppression
(NMS)** using the box overlap (**IoU**) between candidates:

```text
IoU(A,B) = area(A intersect B) / area(A union B)
# NMS keeps the highest-confidence box, drops others with IoU above a threshold
```

```python
import torch
from torchvision.ops import nms

# boxes [N,4] xyxy, scores [N]; drop overlapping duplicates
keep = nms(boxes, scores, iou_threshold=0.5)
final_boxes = boxes[keep]
```

```mermaid
graph LR
    TILE["Large high res tile"] --> BACK["Backbone features"]
    BACK --> HEAD["Detection head many boxes"]
    HEAD --> SCORE["Boxes with class and score"]
    SCORE --> NMS["Non maximum suppression"]
    NMS --> OUT["Final boxes counted and mapped"]
```

Because objects have a known ground size (each pixel is a fixed distance),
you can filter physically impossible detections and convert box centers
into real coordinates through the raster geotransform - turning boxes into
a point layer of ships or aircraft. Benchmarks like **DOTA** and **xView**
drive this work. Remember: detection gives per-object boxes; small,
rotated, clustered targets and NMS by IoU are the defining challenges.
