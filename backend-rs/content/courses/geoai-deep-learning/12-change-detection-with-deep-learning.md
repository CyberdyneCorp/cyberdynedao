# Change detection with deep learning

**Change detection** compares imagery of the **same place at two (or more)
dates** and maps what is different - new buildings, deforestation, flood
extent, a burn scar. It is one of the highest-value Earth-observation
tasks because it turns repeat coverage into alerts.

The hard part is separating **real change** from **nuisance change**:
different sun angle, season, clouds, or a slight misregistration between
dates all shift pixels without anything actually changing on the ground.
So two things come first:

- **Co-register** the images so a pixel at date 1 and date 2 is the same
  ground location (sub-pixel alignment matters).
- **Normalize** illumination and atmosphere so brightness differences are
  not read as change.

The deep-learning approach is usually a **Siamese network**: the *same*
encoder (shared weights) embeds each date, and the decoder learns to map
the *difference* of the two embeddings to a change mask - far more robust
than a raw pixel subtraction:

```python
class SiameseChange(nn.Module):
    def forward(self, img_t1, img_t2):
        f1 = self.encoder(img_t1)      # shared weights
        f2 = self.encoder(img_t2)      # same encoder
        diff = torch.abs(f1 - f2)      # compare in feature space
        return self.decoder(diff)      # -> change probability per pixel
```

A quick pixel baseline is differencing an index between dates, for example
burned area via the normalized burn ratio:

```text
dNBR = NBR_before - NBR_after      # higher dNBR means more severe burn
```

```mermaid
graph LR
    T1["Image date 1"] --> REG["Co register and normalize"]
    T2["Image date 2"] --> REG
    REG --> ENC["Shared encoder both dates"]
    ENC --> DIFF["Compare in feature space"]
    DIFF --> DEC["Decoder"]
    DEC --> MAP["Change mask what differs"]
```

Evaluate with F1 or IoU on the change class, and watch for the imbalance:
most of a scene usually does **not** change, so a model can score high by
predicting "no change" everywhere - weight the loss accordingly. Remember:
align and normalize first, compare in learned feature space with shared
weights, and treat change as the rare, valuable class.
