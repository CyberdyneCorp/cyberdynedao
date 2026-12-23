# Computer vision for progress tracking and defect detection

**Computer vision (CV)** lets software interpret images and video - from
site cameras, phones, and drones - automatically. Two high-value uses on
construction and infrastructure:

- **Progress tracking** - compare what is built against the schedule and
  BIM. Drone photogrammetry produces a **point cloud** of the site; a
  **scan-vs-BIM** comparison shows which elements are in place, so
  progress and earned value are measured from reality, not a status
  meeting.
- **Defect and safety detection** - detect cracks, spalling, corrosion,
  and rebar exposure on structures, or missing hard hats and unsafe zones
  on site. A trained model flags candidates for an engineer to confirm.

The workhorse is a **convolutional neural network (CNN)**. Two task types
matter:

- **Classification** - "is there a crack in this image?" (yes or no).
- **Object detection or segmentation** - "where is the crack, outlined?" -
  which lets you measure it.

```mermaid
graph LR
    CAM["Site cameras drones phones"] --> IMG["Images and point clouds"]
    IMG --> CV["CV model CNN"]
    CV --> PROG["Scan vs BIM progress"]
    CV --> DEF["Crack and defect detection"]
    CV --> SAFE["PPE and safety checks"]
    DEF --> ENG["Engineer confirms and measures"]
```

A concrete crack-detection inference step, using a pretrained detector:

```python
import cv2
from ultralytics import YOLO

model = YOLO("crack_detector.pt")     # a model fine-tuned on labelled cracks
img = cv2.imread("deck_span_7.jpg")

results = model(img)[0]
for box in results.boxes:
    conf = float(box.conf)            # detector confidence 0..1
    if conf > 0.5:                    # keep confident detections
        x1, y1, x2, y2 = map(int, box.xyxy[0])
        cv2.rectangle(img, (x1, y1), (x2, y2), (0, 0, 255), 2)

cv2.imwrite("deck_span_7_flagged.jpg", img)   # for engineer review
```

Two realities of CV in the field:

- **It flags, humans decide.** A confidence score is not a diagnosis. The
  model triages thousands of images down to the few an engineer must look
  at; it does not sign off on structural condition.
- **Data and conditions matter.** Lighting, dust, rust stains and shadows
  fool models trained on clean images. Represent real site conditions in
  the training data, and measure false negatives (missed defects) - the
  costly error - carefully.

Remember: computer vision multiplies an inspector's reach - measuring
progress from reality and surfacing defects across huge image sets - but
the engineer confirms and measures what it flags.
