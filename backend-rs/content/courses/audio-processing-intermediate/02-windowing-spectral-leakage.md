# Windowing & spectral leakage

Each STFT frame is a finite chunk cut from a longer signal. Cutting abruptly with
a **rectangular window** is like multiplying by a box — and a sharp edge in time
splatters energy across frequency, called **spectral leakage**. A single pure
tone smears into a peak with tall **side-lobes** that can hide nearby quiet tones.

The fix is to **taper** the frame to zero at both ends with a smooth window. The
**Hann window**

$$w[n] = 0.5 - 0.5\cos\!\left(\frac{2\pi n}{N-1}\right)$$

is the workhorse; **Hamming**, **Blackman** and others trade main-lobe width
against side-lobe height. A wider main lobe (worse resolution) buys far lower
side-lobes (less leakage). Here is the Hann taper one frame is multiplied by:

```plot
{"title": "The Hann window tapers a frame smoothly to zero", "xLabel": "sample n within frame (0..1)", "yLabel": "weight w[n]", "xRange": [0, 1], "yRange": [0, 1.2], "functions": [{"expr": "0.5 - 0.5*cos(2*pi*x)", "label": "Hann window", "color": "#2563eb"}, {"expr": "1", "label": "rectangular (no taper)", "color": "#dc2626"}]}
```

Rule of thumb: **always window** before an FFT of real audio. Use Hann/Hamming for
general spectra; pick a low-side-lobe window when a weak tone hides next to a loud
one.

**Next:** filters that run on the samples themselves.
