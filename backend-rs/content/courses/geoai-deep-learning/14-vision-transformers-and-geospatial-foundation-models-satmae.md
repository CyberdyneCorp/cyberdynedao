# Vision transformers and geospatial foundation models

CNNs read images through small local filters. A **vision transformer
(ViT)** takes a different route: it cuts the image into a grid of
**patches**, embeds each patch as a token, and uses **self-attention** so
every patch can relate to every other patch directly. That global view
suits large scenes where context far apart matters (a river system, an
urban footprint).

Attention weighs how much each token should attend to the others:

```text
Attention(Q, K, V) = softmax( Q * K^T / sqrt(d) ) * V
```

The bigger shift is the **foundation model** idea. Labels are scarce in
Earth observation, but *unlabelled* imagery is nearly infinite. So you
**pretrain** a large model on huge unlabelled archives with a
**self-supervised** objective, then **fine-tune** it on your small
labelled task. Two geospatial examples:

- **SatMAE** - a **masked autoencoder** for satellite imagery: hide most
  of the image patches and train the model to reconstruct them, so it
  learns structure without any labels. It also handles multispectral bands
  and temporal sequences.
- **Prithvi** - a geospatial foundation model (IBM and NASA) pretrained on
  large volumes of Harmonized Landsat-Sentinel data, released for
  fine-tuning on tasks like flood mapping, burn scars and crop
  segmentation.

```python
# use a pretrained geospatial backbone, then fine-tune a small head
backbone = load_pretrained("prithvi")     # self-supervised on HLS imagery
for p in backbone.parameters():
    p.requires_grad = False               # freeze; train just the head
head = nn.Conv2d(backbone.embed_dim, num_classes, kernel_size=1)
```

```mermaid
graph TD
    ARCH["Huge unlabelled archive"] --> PRE["Self supervised pretrain"]
    PRE --> FM["Foundation model weights"]
    FM --> FT1["Fine tune flood mapping"]
    FM --> FT2["Fine tune crop segmentation"]
    FM --> FT3["Fine tune burn scars"]
```

The payoff: instead of training each task from scratch on scarce labels,
you adapt a model that already understands imagery, reaching good accuracy
with far fewer labels. Remember: ViTs bring global attention over patches,
and geospatial foundation models (SatMAE, Prithvi) pretrain on unlabelled
archives so downstream tasks need only light fine-tuning.
