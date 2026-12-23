
# Deep learning for cellular image analysis

Modern microscopy produces terabytes of images; **deep learning** automates
their analysis. The core task of **segmentation** — drawing the boundary of each
cell or nucleus — is solved by convolutional neural networks. **U-Net** (an
encoder–decoder with skip connections) and generalist tools like **Cellpose**
and **StarDist** segment cells robustly across modalities.

```mermaid
flowchart LR
  IMG["Microscopy image"] --> PRE["Normalize / tile"]
  PRE --> CNN["U-Net / Cellpose encoder-decoder"]
  CNN --> MASK["Instance masks"]
  MASK --> FEAT["Per-cell features (size, intensity, shape)"]
  FEAT --> CLASS["Phenotype classification / profiling"]
```

Other applications: **denoising and restoration** (Noise2Noise, CARE),
**super-resolution** reconstruction from low-res inputs, **virtual staining**
(predicting fluorescence from brightfield), and **morphological profiling**
(Cell Painting -> embeddings for drug discovery). Foundation models pretrained on
large image corpora now transfer to new assays with little labelling.

Model accuracy improves with the amount of **labelled training data** but with
diminishing returns — a saturating learning curve that motivates self-supervised
pretraining:

```plot
{"title": "Segmentation accuracy vs labeled training data", "xLabel": "labeled images (relative)", "yLabel": "validation accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "learning curve", "color": "#2563eb"}]}
```

Care is needed: **batch effects**, domain shift across microscopes, and the need
for proper validation (held-out plates, not just held-out cells) to avoid
overstated performance.

**Next:** the capstone quiz.
