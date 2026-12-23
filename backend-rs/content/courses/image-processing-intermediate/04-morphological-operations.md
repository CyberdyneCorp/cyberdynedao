# Morphological operations

**Morphology** processes **shape**, usually on binary (black/white) images, by
probing them with a small **structuring element** (a disk, square or cross). The
two primitives:

- **Erosion** — a pixel stays on only if the structuring element fits **entirely**
  inside the foreground. Shrinks objects, removes thin protrusions and small specks.
- **Dilation** — turns on a pixel if the element **touches** any foreground. Grows
  objects, fills small holes and gaps.

Composing them gives the workhorses:

- **Opening** = erosion then dilation → removes small bright specks, keeps overall
  size. Great for cleaning salt noise.
- **Closing** = dilation then erosion → fills small dark holes and joins nearby
  blobs.

Other recipes follow: the **morphological gradient** (dilation − erosion) outlines
boundaries; **top-hat / black-hat** isolate features smaller than the element;
**thinning** reduces shapes to skeletons. Morphology is the cheap, reliable
clean-up stage after thresholding — used everywhere from OCR to defect inspection.

**Next:** carving the image into regions — segmentation.
