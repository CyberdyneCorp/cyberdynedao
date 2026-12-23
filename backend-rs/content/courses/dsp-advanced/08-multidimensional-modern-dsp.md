# Multidimensional & modern DSP

Everything so far has been **1-D** signals in time. The same ideas generalise to
**images, video, and volumes**, and connect directly to the wavelet transform and
machine learning that dominate modern signal work.

## 2-D DSP: images

An image is a 2-D signal $x[m,n]$. Convolution becomes a **2-D kernel** sliding
over the image: a blur kernel is a 2-D lowpass, an edge detector (Sobel,
Laplacian) is a 2-D highpass, and the **2-D FFT** reveals spatial frequencies
(used in JPEG, which actually uses the related **DCT** on 8x8 blocks). Sampling
theory still rules - downscale an image without an anti-alias blur and you get
**moire** aliasing, the same effect as audio aliasing in 2-D.

## Wavelets: when frequency is not enough

The FFT tells you **which** frequencies are present but not **when** - it smears
a transient across the whole spectrum. **Wavelets** give a **time-frequency**
view: good time resolution for high frequencies (sharp transients) and good
frequency resolution for low ones (slow trends). Built from the multirate filter
banks of the Intermediate course, they underpin **JPEG-2000** image compression,
denoising, and biomedical transient detection. The trade-off is fundamental
(the uncertainty principle): you cannot have arbitrarily sharp time **and**
frequency resolution at once. Slide the analysis scale to trade one for the other:

```plot
{"title": "Time-frequency trade-off: wide-in-time = narrow-in-frequency (slide scale)", "xLabel": "time", "yLabel": "wavelet amplitude", "xRange": [-5, 5], "yRange": [-1.1, 1.1], "grid": true, "controls": [{"name": "scale", "range": [0.4, 3], "value": 1, "label": "wavelet scale"}], "functions": [{"expr": "exp(-(x/scale)^2/2)*cos(5*x/scale)", "label": "Morlet wavelet"}]}
```

## Modern DSP meets machine learning

The boundary between classical DSP and ML has blurred:

- A **convolutional neural network** is literally banks of **learned FIR filters**
  - the convolution you have used all course, with weights found by training
  instead of by design.
- **Feature front-ends** - the **MFCC** (mel-frequency cepstral coefficients)
  behind speech recognition is FFT + filter bank + log + DCT, pure DSP feeding the
  model.
- DSP still does the **conditioning** (resampling, filtering, denoising, framing,
  spectrograms) that makes the learned model work, and physical-model DSP often
  beats data-hungry ML when the math is known.

```mermaid
flowchart LR
  RAW["raw signal"] --> DSP["DSP front-end: filter, resample, FFT/wavelet"]
  DSP --> FEAT["features (spectrogram / MFCC)"]
  FEAT --> ML["learned model (CNN/RNN)"]
  ML --> OUT["decision"]
```

```matlab
img = imread('cameraman.tif');
kx = [-1 0 1; -2 0 2; -1 0 1];        % Sobel horizontal edge kernel
edges = conv2(double(img), kx, 'same');% 2-D convolution
F = fft2(double(img));                 % 2-D spectrum
```

```python
import numpy as np
img = np.random.rand(64, 64)           # stand-in image
kx = np.array([[-1, 0, 1],             # Sobel horizontal edge kernel
               [-2, 0, 2],
               [-1, 0, 1]])
# 2-D convolution via two nested correlations / FFT2 in practice:
F = np.fft.fft2(img)                    # 2-D spectrum
```

> **Practical insight:** the single most reusable idea in all of DSP is
> **convolution / filtering** - it is the moving average, the FIR filter, the
> image kernel, and the CNN layer, all the same operation. Master it and most of
> signal processing is variations on a theme.

**Next:** where all of this lands in the real world.
