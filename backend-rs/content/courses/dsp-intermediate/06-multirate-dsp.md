# Multirate DSP

**Multirate** systems run different parts at different sample rates - because
processing a signal at a lower rate is cheaper, and because converting between
rates is a daily need (44.1 kHz audio to 48 kHz, sensor downsampling, software
radio).

## Decimation: rate down by M

To lower the rate by an integer factor $M$ you **decimate**: keep every $M$-th
sample. But you must **lowpass filter first** to below the new Nyquist
($f_s/2M$), or everything above it **aliases** down into your band - the same
sampling rule from the Basics course, applied internally.

$$\text{decimate} = \text{anti-alias lowpass} \;\to\; \downarrow M.$$

## Interpolation: rate up by L

To raise the rate by $L$ you **interpolate**: insert $L-1$ zeros between samples
(**upsampling**), which creates spectral **images**, then **lowpass filter** to
remove the images and fill in the gaps smoothly.

$$\text{interpolate} = \uparrow L \;\to\; \text{anti-imaging lowpass}.$$

Arbitrary rational rate changes (like 44.1k -> 48k = $\times 160/147$) combine
both: upsample by $L$, filter, downsample by $M$.

```mermaid
flowchart LR
  X["x[n] @ fs"] --> LP1["lowpass (anti-alias)"]
  LP1 --> DOWN["down-sample by M"]
  DOWN --> Y["y[m] @ fs/M"]
```

## Polyphase: do not compute what you throw away

Naively you filter at the high rate then discard most outputs - wasteful. The
**polyphase decomposition** splits the filter into $M$ sub-filters so you compute
**only the samples you keep**, an $M$-fold speedup. This is what makes real-time
sample-rate conversion and software-defined radio practical.

## Filter banks

Split a signal into frequency **sub-bands**, process each at its own (lower) rate,
then recombine. **Perfect-reconstruction** filter banks underpin **MP3/AAC** audio
and the **wavelet** transform (Advanced course). Slide the number of bands to see
the spectrum carved up:

```plot
{"title": "A uniform filter bank carving the band into sub-bands (slide bands)", "xLabel": "normalized frequency (0..1 Nyquist)", "yLabel": "|H| of each band", "xRange": [0, 1], "yRange": [0, 1.2], "grid": true, "controls": [{"name": "bands", "range": [2, 8], "value": 4, "label": "number of sub-bands"}], "functions": [{"expr": "abs(cos(pi*bands*x))", "label": "overlapping band responses"}]}
```

```matlab
M = 4;
h = fir1(48, 1/M);                 % anti-alias lowpass at fs/(2M)
xf = filter(h, 1, x);
y  = xf(1:M:end);                  % decimate by M
xup = upsample(x, M);              % interpolate: insert zeros ...
yi  = filter(h, 1, xup)*M;         % ... then lowpass
```

```python
import numpy as np
M = 4
h = np.sinc(np.arange(-24, 25)/M)/M            # crude anti-alias lowpass
h *= 0.5 - 0.5*np.cos(2*np.pi*np.arange(49)/48)  # window it
x = np.sin(2*np.pi*0.05*np.arange(400))
xf = np.convolve(x, h, mode="same")
y = xf[::M]                                    # decimate by M
```

> **Practical insight:** the cardinal rule of multirate - **filter before you
> downsample, filter after you upsample**. Forget the anti-alias filter and you
> get irreversible aliasing; forget the anti-imaging filter and you get spectral
> images. Polyphase makes both cheap.

**Next:** what happens with finite-precision arithmetic - fixed-point effects.
