# Motion estimation & compensation

To predict a frame from another, the encoder must figure out **what moved where**.
That is **motion estimation**, and using the result to build the prediction is
**motion compensation**.

```mermaid
flowchart LR
  CUR["Current block"] --> ME["Motion estimation: search reference frame"]
  REF["Reference frame"] --> ME
  ME --> MV["Motion vector (dx, dy)"]
  MV --> MC["Motion compensation: shift reference block"]
  MC --> RES["Residual = current − prediction"]
  RES --> TQ["Transform + quantise residual"]
  MV --> BIT["Bitstream"]
  TQ --> BIT
```

**Block matching** is the standard: divide the frame into blocks (e.g. 16×16
macroblocks), and for each, search a window in the **reference** frame for the best
match — minimising a cost like **SAD** (sum of absolute differences). The offset to
the best match is the **motion vector**; the leftover error is the **residual**,
which is transform-coded like a small image.

Two refinements matter a lot:

- **Sub-pixel motion** — objects rarely move whole pixels, so codecs interpolate the
  reference to half/quarter-pixel positions (using the resampling from the
  Intermediate track) for much better matches.
- **Fast search** — exhaustive search is costly, so encoders use diamond/three-step
  searches and predict each vector from its neighbours.

Decoding is cheap and exact: shift the reference block by the motion vector, add the
decoded residual. **The encoder is hard, the decoder is easy** — by design.

**Next:** putting it together in real codecs.
