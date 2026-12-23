# Semantic segmentation (U-Net) for land cover

**Semantic segmentation** assigns a class to **every pixel**, producing a
dense **land-cover map**: this pixel is water, that one is built-up, the
next is forest. Where classification asks "what is in this tile?",
segmentation asks "what is at every location?" - exactly what mapping
needs.

The dominant architecture is the **U-Net**, an **encoder-decoder** with
**skip connections**:

- The **encoder** (contracting path) downsamples, capturing *what* is
  present with a growing receptive field - like a classifier.
- The **decoder** (expanding path) upsamples back to full resolution,
  recovering *where* things are.
- **Skip connections** copy high-resolution features from the encoder
  straight across to the decoder, so sharp boundaries (a coastline, a
  field edge) are not lost during downsampling. The "U" shape comes from
  drawing the encoder down one side and the decoder up the other.

The output is a class score per pixel; you train with per-pixel
cross-entropy, often plus a **Dice loss** that directly rewards overlap
with the true mask - helpful for thin or rare classes:

```text
Dice = (2 * |Prediction intersect Truth|) / (|Prediction| + |Truth|)
```

```python
import segmentation_models_pytorch as smp

# U-Net with a pretrained encoder, 13 input bands, 6 land-cover classes
model = smp.Unet(
    encoder_name="resnet34",
    in_channels=13,
    classes=6,
)
# logits shape: [batch, 6, H, W] -> argmax over classes gives the map
```

```mermaid
graph LR
    IN["Image tile"] --> E1["Encoder downsample"]
    E1 --> E2["Encoder downsample more"]
    E2 --> B["Bottleneck what is present"]
    B --> D2["Decoder upsample"]
    D2 --> D1["Decoder upsample to full res"]
    D1 --> OUT["Per pixel class map"]
    E1 -->|"skip"| D1
    E2 -->|"skip"| D2
```

Evaluate segmentation with **IoU** (intersection over union) per class and
its mean (**mIoU**), not plain accuracy - accuracy is misleading when one
class dominates the scene. Remember: the encoder finds what, the decoder
and skips restore where, and mIoU tells you how good the map really is.
