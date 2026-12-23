# Video basics & temporal redundancy

A **video** is a sequence of images (**frames**) shown fast enough to look
continuous — typically 24–60 **fps**. That brings two new properties to exploit:

- **Temporal redundancy** — consecutive frames are nearly identical; mostly small
  regions move. Sending each frame whole (like a folder of JPEGs, "Motion JPEG")
  wastes enormous bandwidth.
- **Spatial redundancy** — still present within each frame (handled by DCT/transform
  coding, as in JPEG).

The big idea of video coding is to **predict** a frame from already-decoded ones and
transmit only the small **residual** (the difference). Frame types:

- **I-frame (Intra)** — coded on its own like a JPEG; a random-access entry point.
- **P-frame (Predicted)** — predicted from a **past** frame; send motion + residual.
- **B-frame (Bidirectional)** — predicted from **past and future** frames; smallest,
  but needs frame reordering at the encoder.

Because most frames are P/B and carry only residuals, video compresses **10–100×**
better than sending independent frames — temporal prediction is where the win lives.

**Next:** the engine of prediction — motion estimation.
