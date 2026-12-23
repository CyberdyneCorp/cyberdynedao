# Learning-based vision & applications

For decades, vision used **hand-crafted** features (Sobel, SIFT, HOG) feeding a
classifier. **Convolutional neural networks (CNNs)** flipped this: they **learn** the
filters directly from data.

A CNN stacks:

- **Convolution layers** — banks of small learnable kernels, exactly the convolution
  from the Basics track, but the weights are trained, not fixed. Early layers learn
  edge/colour/blob detectors strikingly similar to Gabor filters and SIFT; deeper
  layers compose them into textures, parts and whole objects — a learned feature
  **hierarchy**.
- **Non-linearities** (ReLU) and **pooling/striding** that shrink spatial size while
  growing the channel (feature) depth.
- A **head** (fully-connected or another conv) for the task.

This powers the modern toolbox: **classification** (ResNet), **detection** (YOLO,
Faster R-CNN), **semantic/instance segmentation** (U-Net, Mask R-CNN), **super-
resolution** and **denoising** (often beating Wiener), **generative** models
(GANs, diffusion) and **vision transformers** that replace convolution with
attention. Learned methods are even entering **codecs** (learned in-loop filters,
end-to-end neural compression).

The throughline of this whole track: **convolution, frequency analysis, prediction
and transform coding** are the foundation — deep learning automates the *choice* of
filters, but the signal-processing ideas underneath are the same ones you have been
building since pixels and sampling.

**Next:** test what you've learned.
