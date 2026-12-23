
# Convolutional networks for sequences and images

A **convolutional neural network** (CNN) slides small learnable filters across
the input, detecting local patterns regardless of position — **translation
invariance**. In genomics, a 1D convolution over a one-hot encoded DNA sequence
learns motifs (e.g. transcription-factor binding sites); in microscopy, 2D
convolutions learn edges then textures then structures.

A convolution computes, for each position, a dot product between the filter and
the local window, producing a **feature map**. **Pooling** then downsamples,
giving robustness and reducing computation.

```mermaid
flowchart LR
  SEQ["One-hot DNA / image"] --> CONV["Conv filters -> feature maps"]
  CONV --> POOL["Pooling"]
  POOL --> CONV2["More conv layers"]
  CONV2 --> FC["Dense layers -> prediction"]
```

CNNs are parameter-efficient: a filter of width 12 over a 4-channel DNA input
has only 48 weights yet scans the whole sequence. Tools like **DeepBind** and
**Basset** used CNNs to predict protein-DNA binding and chromatin
accessibility, often recovering known motifs in their first-layer filters.

A learned motif acts like a saturating detector — once a strong match is found,
the activation plateaus:

```plot
{"title": "Motif detector saturation", "xLabel": "match strength", "yLabel": "activation", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "activation", "color": "#16a34a"}]}
```

**Next:** recurrent networks for ordered data.
